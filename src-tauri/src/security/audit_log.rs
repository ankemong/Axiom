use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: String,
    pub session_id: Option<String>,
    pub action: String,
    pub target: String,
    pub details: Option<serde_json::Value>,
    pub user_decision: Option<String>,
    pub created_at: String,
}

impl AuditEntry {
    /// Create a new audit entry with auto-generated id and timestamp
    pub fn new(
        session_id: Option<String>,
        action: String,
        target: String,
        details: Option<serde_json::Value>,
        user_decision: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            session_id,
            action,
            target,
            details,
            user_decision,
            created_at: Utc::now().to_rfc3339(),
        }
    }
}

/// Audit logger that persists entries to SQLite
pub struct AuditLogger {
    db: Mutex<Option<rusqlite::Connection>>,
}

impl AuditLogger {
    pub fn new() -> Self {
        Self {
            db: Mutex::new(None),
        }
    }

    /// Attach a database connection for persistence
    pub fn with_connection(&self, conn: rusqlite::Connection) {
        if let Ok(mut guard) = self.db.lock() {
            *guard = Some(conn);
        }
    }

    pub fn log(&self, entry: AuditEntry) -> Result<()> {
        // Always log to stdout for immediate visibility
        log::info!(
            "Audit: {} on {} (session: {:?})",
            entry.action,
            entry.target,
            entry.session_id
        );

        // Persist to database if connection is available
        if let Ok(guard) = self.db.lock() {
            if let Some(conn) = guard.as_ref() {
                let details_json = entry
                    .details
                    .as_ref()
                    .map(|v| v.to_string())
                    .unwrap_or_default();

                conn.execute(
                    "INSERT INTO audit_logs (id, session_id, action, target, details, user_decision, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    rusqlite::params![
                        entry.id,
                        entry.session_id,
                        entry.action,
                        entry.target,
                        details_json,
                        entry.user_decision,
                        entry.created_at,
                    ],
                )?;
            }
        }

        Ok(())
    }
}

impl Default for AuditLogger {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_entry_creation() {
        let entry = AuditEntry::new(
            Some("sess-123".to_string()),
            "file_read".to_string(),
            "/src/main.rs".to_string(),
            None,
            None,
        );

        assert!(!entry.id.is_empty());
        assert_eq!(entry.session_id, Some("sess-123".to_string()));
        assert_eq!(entry.action, "file_read");
        assert_eq!(entry.target, "/src/main.rs");
        assert!(!entry.created_at.is_empty());
    }

    #[test]
    fn test_audit_logger_creation() {
        let logger = AuditLogger::new();
        assert!(logger.db.lock().unwrap().is_none());
    }

    #[test]
    fn test_audit_log_without_connection() {
        let logger = AuditLogger::new();
        let entry = AuditEntry::new(
            None,
            "test_action".to_string(),
            "test_target".to_string(),
            None,
            None,
        );

        // Should not panic even without a database connection
        let result = logger.log(entry);
        assert!(result.is_ok());
    }

    #[test]
    fn test_audit_log_with_connection() {
        let logger = AuditLogger::new();
        let conn = rusqlite::Connection::open_in_memory().unwrap();

        // Create the audit_logs table
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS audit_logs (
                id TEXT PRIMARY KEY,
                session_id TEXT,
                action TEXT NOT NULL,
                target TEXT NOT NULL,
                details TEXT,
                user_decision TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP
            );",
        )
        .unwrap();

        logger.with_connection(conn);

        let entry = AuditEntry::new(
            Some("sess-456".to_string()),
            "file_write".to_string(),
            "/src/test.rs".to_string(),
            Some(serde_json::json!({ "bytes": 1024 })),
            Some("approved".to_string()),
        );

        let result = logger.log(entry);
        assert!(result.is_ok());

        // Verify the entry was persisted
        let conn = logger.db.lock().unwrap();
        let conn_ref = conn.as_ref().unwrap();
        let count: i32 = conn_ref
            .query_row("SELECT COUNT(*) FROM audit_logs", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }
}
