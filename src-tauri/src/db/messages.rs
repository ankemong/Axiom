use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub tool_calls: Option<serde_json::Value>,
    pub tool_results: Option<serde_json::Value>,
    pub created_at: String,
}

/// Message storage operations backed by SQLite
pub struct MessageStore {
    conn: Connection,
}

impl MessageStore {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    pub fn create(
        &mut self,
        session_id: &str,
        role: &str,
        content: &str,
        tool_calls: Option<&serde_json::Value>,
        tool_results: Option<&serde_json::Value>,
    ) -> Result<Message> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        let tool_calls_json = tool_calls.map(|v| v.to_string());
        let tool_results_json = tool_results.map(|v| v.to_string());

        self.conn.execute(
            "INSERT INTO messages (id, session_id, role, content, tool_calls, tool_results, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, session_id, role, content, tool_calls_json, tool_results_json, now],
        ).context("Failed to insert message")?;

        // Update session's updated_at timestamp
        self.conn.execute(
            "UPDATE sessions SET updated_at = ?1 WHERE id = ?2",
            params![now, session_id],
        ).ok();

        Ok(Message {
            id,
            session_id: session_id.to_string(),
            role: role.to_string(),
            content: content.to_string(),
            tool_calls: tool_calls.cloned(),
            tool_results: tool_results.cloned(),
            created_at: now,
        })
    }

    pub fn list_by_session(&self, session_id: &str) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session_id, role, content, tool_calls, tool_results, created_at FROM messages WHERE session_id = ?1 ORDER BY created_at ASC",
        ).context("Failed to prepare statement")?;

        let messages = stmt
            .query_map(params![session_id], |row| {
                let tool_calls: Option<String> = row.get(4)?;
                let tool_results: Option<String> = row.get(5)?;

                Ok(Message {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    role: row.get(2)?,
                    content: row.get(3)?,
                    tool_calls: tool_calls
                        .and_then(|s| serde_json::from_str(&s).ok()),
                    tool_results: tool_results
                        .and_then(|s| serde_json::from_str(&s).ok()),
                    created_at: row.get(6)?,
                })
            })
            .context("Failed to query messages")?
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to collect messages")?;

        Ok(messages)
    }

    pub fn get(&self, id: &str) -> Result<Option<Message>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, session_id, role, content, tool_calls, tool_results, created_at FROM messages WHERE id = ?1",
        ).context("Failed to prepare statement")?;

        let message = stmt
            .query_row(params![id], |row| {
                let tool_calls: Option<String> = row.get(4)?;
                let tool_results: Option<String> = row.get(5)?;

                Ok(Message {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    role: row.get(2)?,
                    content: row.get(3)?,
                    tool_calls: tool_calls
                        .and_then(|s| serde_json::from_str(&s).ok()),
                    tool_results: tool_results
                        .and_then(|s| serde_json::from_str(&s).ok()),
                    created_at: row.get(6)?,
                })
            })
            .optional()
            .context("Failed to query message")?;

        Ok(message)
    }

    pub fn delete_by_session(&mut self, session_id: &str) -> Result<usize> {
        let count = self.conn.execute(
            "DELETE FROM messages WHERE session_id = ?1",
            params![session_id],
        ).context("Failed to delete messages")?;

        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_store() -> MessageStore {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_schema(&conn).unwrap();
        // Insert a test session first
        conn.execute(
            "INSERT INTO sessions (id, workspace_path) VALUES ('test-session', '/test')",
            [],
        ).unwrap();
        MessageStore::new(conn)
    }

    #[test]
    fn test_create_and_list() {
        let mut store = create_test_store();
        let msg = store
            .create("test-session", "user", "Hello", None, None)
            .unwrap();
        assert_eq!(msg.content, "Hello");
        assert_eq!(msg.role, "user");

        let messages = store.list_by_session("test-session").unwrap();
        assert_eq!(messages.len(), 1);
    }

    #[test]
    fn test_list_empty() {
        let store = create_test_store();
        let messages = store.list_by_session("test-session").unwrap();
        assert!(messages.is_empty());
    }
}
