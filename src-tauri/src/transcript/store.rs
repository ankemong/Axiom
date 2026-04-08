//! Transcript Persistence Layer
//!
//! SQLite-backed persistence for transcript data.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json;
use uuid::Uuid;

use super::{
    Attachment, BlockId, DiagnosticSeverity, PatchHistoryEntry,
    PatchHistoryProjection, PatchStatus, PendingOperation, PendingOperationType,
    PreviewState, RecoveryMetadata, SessionId, ToolCallRecord,
    ToolStatus, ToolTimelineEntry, ToolTimelineProjection, Transcript, TranscriptBlock,
    UsageRecord,
};

/// SQLite-backed transcript store
pub struct TranscriptStore {
    conn: Connection,
}

impl TranscriptStore {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Initialize the transcript tables
    pub fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS transcripts (
                session_id TEXT PRIMARY KEY,
                workspace_path TEXT NOT NULL,
                name TEXT,
                turn_number INTEGER DEFAULT 0,
                recovery_json TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS transcript_blocks (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                block_type TEXT NOT NULL,
                block_json TEXT NOT NULL,
                sequence INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (session_id) REFERENCES transcripts(session_id)
            );

            CREATE INDEX IF NOT EXISTS idx_blocks_session ON transcript_blocks(session_id, sequence);
            CREATE INDEX IF NOT EXISTS idx_blocks_type ON transcript_blocks(session_id, block_type);
            ",
        ).context("Failed to initialize transcript schema")?;
        Ok(())
    }

    /// Create a new transcript
    pub fn create(&mut self, session_id: &SessionId, workspace_path: &str) -> Result<Transcript> {
        let now = Utc::now().to_rfc3339();
        let recovery_json = serde_json::to_string(&RecoveryMetadata::default())?;

        self.conn.execute(
            "INSERT INTO transcripts (session_id, workspace_path, turn_number, recovery_json, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![session_id, workspace_path, 0, recovery_json, now, now],
        ).context("Failed to insert transcript")?;

        Ok(Transcript::new(session_id.clone(), workspace_path.to_string()))
    }

    /// Load a transcript by session ID
    pub fn load(&self, session_id: &SessionId) -> Result<Option<Transcript>> {
        let mut stmt = self.conn.prepare(
            "SELECT session_id, workspace_path, name, turn_number, recovery_json, created_at, updated_at FROM transcripts WHERE session_id = ?1",
        ).context("Failed to prepare transcript query")?;

        let result = stmt
            .query_row(params![session_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i32>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })
            .optional()
            .context("Failed to query transcript")?;

        let Some((sid, workspace_path, name, turn_number, recovery_json, created_at, updated_at)) = result else {
            return Ok(None);
        };

        let recovery: RecoveryMetadata = serde_json::from_str(&recovery_json)
            .unwrap_or_default();

        // Load blocks
        let blocks = self.load_blocks(&sid)?;

        let created_at: DateTime<Utc> = created_at.parse().unwrap_or_else(|_| Utc::now());
        let updated_at: DateTime<Utc> = updated_at.parse().unwrap_or_else(|_| Utc::now());

        Ok(Some(Transcript {
            session_id: sid,
            workspace_path,
            name,
            blocks,
            turn_number: turn_number as u32,
            recovery,
            created_at,
            updated_at,
        }))
    }

    /// Load blocks for a transcript
    fn load_blocks(&self, session_id: &SessionId) -> Result<Vec<TranscriptBlock>> {
        let mut stmt = self.conn.prepare(
            "SELECT block_json FROM transcript_blocks WHERE session_id = ?1 ORDER BY sequence ASC",
        ).context("Failed to prepare blocks query")?;

        let blocks = stmt
            .query_map(params![session_id], |row| {
                let json: String = row.get(0)?;
                Ok(json)
            })
            .context("Failed to query blocks")?
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to collect blocks")?;

        blocks
            .into_iter()
            .map(|json| {
                serde_json::from_str(&json).context("Failed to deserialize block")
            })
            .collect()
    }

    /// Save a transcript (full update)
    pub fn save(&mut self, transcript: &Transcript) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let recovery_json = serde_json::to_string(&transcript.recovery)?;

        self.conn.execute(
            "UPDATE transcripts SET name = ?1, turn_number = ?2, recovery_json = ?3, updated_at = ?4 WHERE session_id = ?5",
            params![transcript.name, transcript.turn_number as i32, recovery_json, now, transcript.session_id],
        ).context("Failed to update transcript")?;

        Ok(())
    }

    /// Append a block to a transcript
    pub fn append_block(&mut self, session_id: &SessionId, block: &TranscriptBlock) -> Result<BlockId> {
        let id = uuid::Uuid::new_v4().to_string();
        let block_json = serde_json::to_string(block)?;
        let created_at = Utc::now().to_rfc3339();

        // Get next sequence number
        let sequence: i32 = self.conn.query_row(
            "SELECT COALESCE(MAX(sequence), -1) + 1 FROM transcript_blocks WHERE session_id = ?1",
            params![session_id],
            |row| row.get(0),
        ).unwrap_or(0);

        self.conn.execute(
            "INSERT INTO transcript_blocks (id, session_id, block_type, block_json, sequence, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, session_id, block.block_type(), block_json, sequence, created_at],
        ).context("Failed to insert block")?;

        // Update transcript's updated_at
        self.conn.execute(
            "UPDATE transcripts SET updated_at = ?1 WHERE session_id = ?2",
            params![created_at, session_id],
        ).ok();

        Ok(id)
    }

    /// Get the sequence number of the last block
    pub fn last_block_sequence(&self, session_id: &SessionId) -> Result<i32> {
        let sequence: i32 = self.conn.query_row(
            "SELECT COALESCE(MAX(sequence), -1) FROM transcript_blocks WHERE session_id = ?1",
            params![session_id],
            |row| row.get(0),
        ).unwrap_or(-1);
        Ok(sequence)
    }

    /// Delete a transcript and all its blocks
    pub fn delete(&mut self, session_id: &SessionId) -> Result<()> {
        self.conn.execute(
            "DELETE FROM transcript_blocks WHERE session_id = ?1",
            params![session_id],
        ).context("Failed to delete transcript blocks")?;

        self.conn.execute(
            "DELETE FROM transcripts WHERE session_id = ?1",
            params![session_id],
        ).context("Failed to delete transcript")?;

        Ok(())
    }

    /// List all transcripts (lightweight)
    pub fn list(&self) -> Result<Vec<TranscriptSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT session_id, workspace_path, name, turn_number, created_at, updated_at FROM transcripts ORDER BY updated_at DESC",
        ).context("Failed to prepare transcript list query")?;

        let summaries = stmt
            .query_map([], |row| {
                Ok(TranscriptSummary {
                    session_id: row.get(0)?,
                    workspace_path: row.get(1)?,
                    name: row.get(2)?,
                    turn_number: row.get::<_, i32>(3)? as u32,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            })
            .context("Failed to query transcripts")?
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to collect transcripts")?;

        Ok(summaries)
    }

    /// Update recovery metadata
    pub fn update_recovery(&mut self, session_id: &SessionId, recovery: &RecoveryMetadata) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let recovery_json = serde_json::to_string(recovery)?;

        self.conn.execute(
            "UPDATE transcripts SET recovery_json = ?1, updated_at = ?2 WHERE session_id = ?3",
            params![recovery_json, now, session_id],
        ).context("Failed to update recovery metadata")?;

        Ok(())
    }

    /// Get blocks of a specific type
    pub fn get_blocks_by_type(&self, session_id: &SessionId, block_type: &str) -> Result<Vec<TranscriptBlock>> {
        let mut stmt = self.conn.prepare(
            "SELECT block_json FROM transcript_blocks WHERE session_id = ?1 AND block_type = ?2 ORDER BY sequence ASC",
        ).context("Failed to prepare blocks query")?;

        let blocks = stmt
            .query_map(params![session_id, block_type], |row| {
                let json: String = row.get(0)?;
                Ok(json)
            })
            .context("Failed to query blocks")?
            .collect::<Result<Vec<_>, _>>()
            .context("Failed to collect blocks")?;

        blocks
            .into_iter()
            .map(|json| {
                serde_json::from_str(&json).context("Failed to deserialize block")
            })
            .collect()
    }
}

/// Lightweight summary of a transcript for listing
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranscriptSummary {
    pub session_id: SessionId,
    pub workspace_path: String,
    pub name: Option<String>,
    pub turn_number: u32,
    pub created_at: String,
    pub updated_at: String,
}

/// Helper trait to get block type name
trait BlockTypeName {
    fn block_type(&self) -> &'static str;
}

impl BlockTypeName for TranscriptBlock {
    fn block_type(&self) -> &'static str {
        match self {
            TranscriptBlock::UserMessage { .. } => "user_message",
            TranscriptBlock::AssistantResponse { .. } => "assistant_response",
            TranscriptBlock::ToolExecution { .. } => "tool_execution",
            TranscriptBlock::PatchRecord { .. } => "patch_record",
            TranscriptBlock::PreviewSnapshot { .. } => "preview_snapshot",
            TranscriptBlock::DiagnosticRecord { .. } => "diagnostic_record",
            TranscriptBlock::Checkpoint { .. } => "checkpoint",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_store() -> TranscriptStore {
        let conn = Connection::open_in_memory().unwrap();
        let store = TranscriptStore::new(conn);
        store.init_schema().unwrap();
        store
    }

    #[test]
    fn test_create_transcript() {
        let mut store = create_test_store();
        let transcript = store.create(&"session-1".to_string(), "/workspace").unwrap();
        
        assert_eq!(transcript.session_id, "session-1");
        assert_eq!(transcript.workspace_path, "/workspace");
        assert!(transcript.blocks.is_empty());
    }

    #[test]
    fn test_load_transcript() {
        let mut store = create_test_store();
        store.create(&"session-1".to_string(), "/workspace").unwrap();
        
        let loaded = store.load(&"session-1".to_string()).unwrap();
        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().workspace_path, "/workspace");
    }

    #[test]
    fn test_append_block() {
        let mut store = create_test_store();
        store.create(&"session-1".to_string(), "/workspace").unwrap();
        
        let block = TranscriptBlock::UserMessage {
            id: "msg-1".to_string(),
            content: "Hello".to_string(),
            attachments: Vec::new(),
            created_at: Utc::now(),
        };
        
        let block_id = store.append_block(&"session-1".to_string(), &block).unwrap();
        assert!(!block_id.is_empty());
        
        let loaded = store.load(&"session-1".to_string()).unwrap().unwrap();
        assert_eq!(loaded.blocks.len(), 1);
    }

    #[test]
    fn test_list_transcripts() {
        let mut store = create_test_store();
        store.create(&"session-1".to_string(), "/workspace1").unwrap();
        store.create(&"session-2".to_string(), "/workspace2").unwrap();
        
        let list = store.list().unwrap();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_delete_transcript() {
        let mut store = create_test_store();
        store.create(&"session-1".to_string(), "/workspace").unwrap();
        
        store.delete(&"session-1".to_string()).unwrap();
        
        let loaded = store.load(&"session-1".to_string()).unwrap();
        assert!(loaded.is_none());
    }

    #[test]
    fn test_get_blocks_by_type() {
        let mut store = create_test_store();
        store.create(&"session-1".to_string(), "/workspace").unwrap();
        
        store.append_block(&"session-1".to_string(), &TranscriptBlock::UserMessage {
            id: "msg-1".to_string(),
            content: "Hello".to_string(),
            attachments: Vec::new(),
            created_at: Utc::now(),
        }).unwrap();
        
        store.append_block(&"session-1".to_string(), &TranscriptBlock::ToolExecution {
            id: "tool-1".to_string(),
            call_id: "call-1".to_string(),
            tool_name: "test".to_string(),
            input: serde_json::json!({}),
            output: serde_json::json!({}),
            success: true,
            duration_ms: 100,
            created_at: Utc::now(),
        }).unwrap();
        
        let tool_blocks = store.get_blocks_by_type(&"session-1".to_string(), "tool_execution").unwrap();
        assert_eq!(tool_blocks.len(), 1);
    }
}
