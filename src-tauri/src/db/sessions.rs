use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub name: Option<String>,
    pub workspace_path: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Session storage operations backed by SQLite
pub struct SessionStore {
    conn: Connection,
}

impl SessionStore {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    pub fn create(&mut self, workspace_path: &str) -> Result<Session> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO sessions (id, workspace_path, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, workspace_path, now, now],
        ).context("Failed to insert session")?;

        Ok(Session {
            id: id.clone(),
            name: None,
            workspace_path: workspace_path.to_string(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn list(&self) -> Result<Vec<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, workspace_path, created_at, updated_at FROM sessions ORDER BY updated_at DESC",
        ).context("Failed to prepare statement")?;

        let sessions = stmt
            .query_map([], |row| {
                Ok(Session {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    workspace_path: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })
            .context("Failed to query sessions")?
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to collect sessions")?;

        Ok(sessions)
    }

    pub fn get(&self, id: &str) -> Result<Option<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, workspace_path, created_at, updated_at FROM sessions WHERE id = ?1",
        ).context("Failed to prepare statement")?;

        let session = stmt
            .query_row(params![id], |row| {
                Ok(Session {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    workspace_path: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })
            .optional()
            .context("Failed to query session")?;

        Ok(session)
    }

    pub fn update_name(&mut self, id: &str, name: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE sessions SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![name, now, id],
        ).context("Failed to update session name")?;
        Ok(())
    }

    pub fn delete(&mut self, id: &str) -> Result<()> {
        // Delete associated messages first (foreign key)
        self.conn.execute(
            "DELETE FROM messages WHERE session_id = ?1",
            params![id],
        ).context("Failed to delete session messages")?;

        self.conn.execute(
            "DELETE FROM sessions WHERE id = ?1",
            params![id],
        ).context("Failed to delete session")?;

        Ok(())
    }

    /// Get the most recently updated session
    pub fn get_latest(&self) -> Result<Option<Session>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, workspace_path, created_at, updated_at FROM sessions ORDER BY updated_at DESC LIMIT 1",
        ).context("Failed to prepare statement")?;

        let session = stmt
            .query_row([], |row| {
                Ok(Session {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    workspace_path: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })
            .optional()
            .context("Failed to query latest session")?;

        Ok(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_store() -> SessionStore {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_schema(&conn).unwrap();
        SessionStore::new(conn)
    }

    #[test]
    fn test_create_and_list() {
        let mut store = create_test_store();
        let session = store.create("/test/workspace").unwrap();
        assert_eq!(session.workspace_path, "/test/workspace");
        assert!(session.name.is_none());

        let sessions = store.list().unwrap();
        assert_eq!(sessions.len(), 1);
    }

    #[test]
    fn test_get_nonexistent() {
        let store = create_test_store();
        let session = store.get("nonexistent").unwrap();
        assert!(session.is_none());
    }

    #[test]
    fn test_delete() {
        let mut store = create_test_store();
        let session = store.create("/test/workspace").unwrap();
        store.delete(&session.id).unwrap();
        let sessions = store.list().unwrap();
        assert!(sessions.is_empty());
    }
}
