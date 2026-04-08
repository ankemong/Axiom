use serde::{Deserialize, Serialize};
use tauri::State;

use crate::db::sessions::SessionStore;
use crate::state::AppState;

#[derive(Debug, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub name: Option<String>,
    pub workspace_path: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<crate::db::sessions::Session> for SessionInfo {
    fn from(s: crate::db::sessions::Session) -> Self {
        SessionInfo {
            id: s.id,
            name: s.name,
            workspace_path: s.workspace_path,
            created_at: s.created_at,
            updated_at: s.updated_at,
        }
    }
}

/// Create a new session and persist to SQLite
#[tauri::command]
pub async fn create_session(
    workspace_path: String,
    name: Option<String>,
    state: State<'_, AppState>,
) -> Result<SessionInfo, String> {
    // Take the db mutex, then create a store from the connection
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;

    // We need to move the connection out temporarily - instead, we'll
    // use the connection reference directly. Since rusqlite Connection
    // is behind a Mutex, we can't create a SessionStore that owns it.
    // Instead, we'll operate on the connection directly here.
    let session = create_session_in_db(&db_guard, &workspace_path, name.as_deref())
        .map_err(|e| format!("Failed to create session: {}", e))?;

    log::info!("Created session {} for workspace: {}", session.id, workspace_path);
    drop(db_guard); // Release mutex before returning
    Ok(session.into())
}

/// List all sessions from SQLite
#[tauri::command]
pub async fn list_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<SessionInfo>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let sessions = list_sessions_from_db(&db_guard)
        .map_err(|e| format!("Failed to list sessions: {}", e))?;
    drop(db_guard);
    Ok(sessions.into_iter().map(SessionInfo::from).collect())
}

// --- Internal DB operations ---

fn create_session_in_db(
    conn: &rusqlite::Connection,
    workspace_path: &str,
    name: Option<&str>,
) -> anyhow::Result<crate::db::sessions::Session> {
    use anyhow::Context;
    use chrono::Utc;
    use rusqlite::params;
    use uuid::Uuid;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let name_opt = name.filter(|s| !s.is_empty());

    conn.execute(
        "INSERT INTO sessions (id, name, workspace_path, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, name_opt, workspace_path, now, now],
    ).context("Failed to insert session")?;

    Ok(crate::db::sessions::Session {
        id: id.clone(),
        name: name_opt.map(|s| s.to_string()),
        workspace_path: workspace_path.to_string(),
        created_at: now.clone(),
        updated_at: now,
    })
}

fn list_sessions_from_db(
    conn: &rusqlite::Connection,
) -> anyhow::Result<Vec<crate::db::sessions::Session>> {
    use anyhow::Context;
    use rusqlite::params;

    let mut stmt = conn.prepare(
        "SELECT id, name, workspace_path, created_at, updated_at FROM sessions ORDER BY updated_at DESC",
    ).context("Failed to prepare statement")?;

    let sessions = stmt
        .query_map(params![], |row| {
            Ok(crate::db::sessions::Session {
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

/// Get a single session by ID
#[tauri::command]
pub async fn get_session(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<SessionInfo, String> {
    use anyhow::Context;
    use rusqlite::params;

    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let session = db_guard
        .query_row(
            "SELECT id, name, workspace_path, created_at, updated_at FROM sessions WHERE id = ?1",
            params![session_id],
            |row| {
                Ok(crate::db::sessions::Session {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    workspace_path: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )
        .context("Session not found")
        .map_err(|e| e.to_string())?;

    drop(db_guard);
    Ok(session.into())
}

/// Delete a session by ID
#[tauri::command]
pub async fn delete_session(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    use anyhow::Context;
    use rusqlite::params;

    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let rows = db_guard
        .execute("DELETE FROM sessions WHERE id = ?1", params![session_id])
        .context("Failed to delete session")
        .map_err(|e| e.to_string())?;

    drop(db_guard);
    Ok(rows > 0)
}
