use serde::{Deserialize, Serialize};
use tauri::State;

use crate::state::AppState;

#[derive(Debug, Serialize, Deserialize)]
pub struct MessageInfo {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub tool_calls: Option<serde_json::Value>,
    pub tool_results: Option<serde_json::Value>,
    pub created_at: String,
}

impl From<crate::db::messages::Message> for MessageInfo {
    fn from(m: crate::db::messages::Message) -> Self {
        MessageInfo {
            id: m.id,
            session_id: m.session_id,
            role: m.role,
            content: m.content,
            tool_calls: m.tool_calls,
            tool_results: m.tool_results,
            created_at: m.created_at,
        }
    }
}

/// Save a message to the database
#[tauri::command]
pub async fn save_message(
    session_id: String,
    role: String,
    content: String,
    state: State<'_, AppState>,
) -> Result<MessageInfo, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let message = save_message_in_db(&db_guard, &session_id, &role, &content)
        .map_err(|e| format!("Failed to save message: {}", e))?;
    drop(db_guard);
    Ok(message.into())
}

/// Get all messages for a session
#[tauri::command]
pub async fn get_messages(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<MessageInfo>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let messages = get_messages_from_db(&db_guard, &session_id)
        .map_err(|e| format!("Failed to get messages: {}", e))?;
    drop(db_guard);
    Ok(messages.into_iter().map(MessageInfo::from).collect())
}

// --- Internal DB operations ---

fn save_message_in_db(
    conn: &rusqlite::Connection,
    session_id: &str,
    role: &str,
    content: &str,
) -> anyhow::Result<crate::db::messages::Message> {
    use anyhow::Context;
    use chrono::Utc;
    use rusqlite::params;
    use uuid::Uuid;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO messages (id, session_id, role, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, session_id, role, content, now],
    ).context("Failed to insert message")?;

    // Update session timestamp
    conn.execute(
        "UPDATE sessions SET updated_at = ?1 WHERE id = ?2",
        params![now, session_id],
    ).ok();

    Ok(crate::db::messages::Message {
        id,
        session_id: session_id.to_string(),
        role: role.to_string(),
        content: content.to_string(),
        tool_calls: None,
        tool_results: None,
        created_at: now,
    })
}

fn get_messages_from_db(
    conn: &rusqlite::Connection,
    session_id: &str,
) -> anyhow::Result<Vec<crate::db::messages::Message>> {
    use anyhow::Context;
    use rusqlite::params;

    let mut stmt = conn.prepare(
        "SELECT id, session_id, role, content, tool_calls, tool_results, created_at FROM messages WHERE session_id = ?1 ORDER BY created_at ASC",
    ).context("Failed to prepare statement")?;

    let messages = stmt
        .query_map(params![session_id], |row| {
            let tool_calls: Option<String> = row.get(4)?;
            let tool_results: Option<String> = row.get(5)?;

            Ok(crate::db::messages::Message {
                id: row.get(0)?,
                session_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                tool_calls: tool_calls.and_then(|s| serde_json::from_str(&s).ok()),
                tool_results: tool_results.and_then(|s| serde_json::from_str(&s).ok()),
                created_at: row.get(6)?,
            })
        })
        .context("Failed to query messages")?
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to collect messages")?;

    Ok(messages)
}
