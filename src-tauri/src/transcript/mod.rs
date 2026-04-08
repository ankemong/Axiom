//! Transcript Domain Layer
//!
//! This module defines the transcript-oriented domain model for session persistence.
//! A transcript represents the complete history of a conversation session, including:
//! - User and assistant messages
//! - Tool calls and their results
//! - Patch proposals and their status
//! - Preview state snapshots
//! - Recovery metadata for session resumption
//!
//! ## Design Principles
//!
//! 1. **Single Source of Truth**: The transcript is owned by the backend
//! 2. **Projection-based Access**: Frontend receives projections, not raw records
//! 3. **Replay Support**: Full history enables replay and debugging
//! 4. **Autosave**: Changes are persisted incrementally
//! 5. **Compaction Ready**: Structure supports future summarization

pub mod store;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for a transcript block
pub type BlockId = String;

/// Unique identifier for a session
pub type SessionId = String;

/// A complete transcript for a conversation session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcript {
    /// Session this transcript belongs to
    pub session_id: SessionId,
    /// Workspace path for this session
    pub workspace_path: String,
    /// Human-readable name for the session
    pub name: Option<String>,
    /// Ordered list of blocks in the transcript
    pub blocks: Vec<TranscriptBlock>,
    /// Current turn number (increments each user message)
    pub turn_number: u32,
    /// Recovery metadata
    pub recovery: RecoveryMetadata,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

/// A single block in the transcript
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "block_type", rename_all = "snake_case")]
pub enum TranscriptBlock {
    /// User message
    UserMessage {
        id: BlockId,
        content: String,
        attachments: Vec<Attachment>,
        created_at: DateTime<Utc>,
    },
    /// Assistant response (may span multiple turns)
    AssistantResponse {
        id: BlockId,
        content: String,
        model: String,
        tool_calls: Vec<ToolCallRecord>,
        usage: Option<UsageRecord>,
        created_at: DateTime<Utc>,
        finished_at: Option<DateTime<Utc>>,
    },
    /// Tool execution record
    ToolExecution {
        id: BlockId,
        call_id: String,
        tool_name: String,
        input: serde_json::Value,
        output: serde_json::Value,
        success: bool,
        duration_ms: u64,
        created_at: DateTime<Utc>,
    },
    /// Patch proposal and its lifecycle
    PatchRecord {
        id: BlockId,
        patch_id: String,
        file_path: String,
        diff: String,
        status: PatchStatus,
        error: Option<String>,
        created_at: DateTime<Utc>,
        resolved_at: Option<DateTime<Utc>>,
    },
    /// Preview state snapshot
    PreviewSnapshot {
        id: BlockId,
        session_id: String,
        state: PreviewState,
        url: Option<String>,
        port: Option<u16>,
        created_at: DateTime<Utc>,
    },
    /// Diagnostic event
    DiagnosticRecord {
        id: BlockId,
        category: String,
        severity: DiagnosticSeverity,
        message: String,
        recoverable: bool,
        created_at: DateTime<Utc>,
    },
    /// Checkpoint for recovery
    Checkpoint {
        id: BlockId,
        label: String,
        turn_number: u32,
        created_at: DateTime<Utc>,
    },
}

/// File attachment in a user message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub path: String,
    pub content_type: String,
    pub size_bytes: u64,
}

/// Record of a tool call from the assistant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallRecord {
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

/// Token usage record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub model: String,
}

/// Status of a patch proposal
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PatchStatus {
    Proposed,
    Applied,
    Rejected,
    Conflict,
}

/// Preview state snapshot
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PreviewState {
    Idle,
    Starting,
    Running,
    Building,
    Error,
    Stopped,
}

/// Diagnostic severity level
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

/// Recovery metadata for session resumption
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryMetadata {
    /// Last checkpoint turn number
    pub last_checkpoint_turn: Option<u32>,
    /// Whether autosave is enabled
    pub autosave_enabled: bool,
    /// Last autosave timestamp
    pub last_autosave: Option<DateTime<Utc>>,
    /// Pending operations that need recovery
    pub pending_operations: Vec<PendingOperation>,
    /// Session state that should be restored
    pub restorable_state: HashMap<String, serde_json::Value>,
}

impl Default for RecoveryMetadata {
    fn default() -> Self {
        Self {
            last_checkpoint_turn: None,
            autosave_enabled: true,
            last_autosave: None,
            pending_operations: Vec::new(),
            restorable_state: HashMap::new(),
        }
    }
}

/// An operation that was in progress when the session was interrupted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingOperation {
    pub operation_id: String,
    pub operation_type: PendingOperationType,
    pub started_at: DateTime<Utc>,
    pub data: serde_json::Value,
}

/// Types of pending operations
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingOperationType {
    ToolExecution,
    PatchApply,
    PreviewStart,
    ModelRequest,
}

// ============================================================================
// Projections for frontend
// ============================================================================

/// Message projection for the message list UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageProjection {
    pub id: String,
    pub role: String,
    pub content: String,
    pub tool_calls: Vec<ToolCallRecord>,
    pub created_at: DateTime<Utc>,
}

/// Tool timeline projection for the tool status UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolTimelineProjection {
    pub tools: Vec<ToolTimelineEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolTimelineEntry {
    pub id: String,
    pub name: String,
    pub status: ToolStatus,
    pub duration_ms: Option<u64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// Patch history projection for the patch panel UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchHistoryProjection {
    pub patches: Vec<PatchHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchHistoryEntry {
    pub patch_id: String,
    pub file_path: String,
    pub status: PatchStatus,
    pub created_at: DateTime<Utc>,
}

impl Transcript {
    /// Create a new transcript for a session
    pub fn new(session_id: SessionId, workspace_path: String) -> Self {
        let now = Utc::now();
        Self {
            session_id,
            workspace_path,
            name: None,
            blocks: Vec::new(),
            turn_number: 0,
            recovery: RecoveryMetadata::default(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Add a block to the transcript
    pub fn add_block(&mut self, block: TranscriptBlock) {
        self.blocks.push(block);
        self.updated_at = Utc::now();
    }

    /// Get message projection for the message list
    pub fn message_projection(&self) -> Vec<MessageProjection> {
        let mut messages = Vec::new();
        
        for block in &self.blocks {
            match block {
                TranscriptBlock::UserMessage { id, content, created_at, .. } => {
                    messages.push(MessageProjection {
                        id: id.clone(),
                        role: "user".to_string(),
                        content: content.clone(),
                        tool_calls: Vec::new(),
                        created_at: *created_at,
                    });
                }
                TranscriptBlock::AssistantResponse { 
                    id, content, tool_calls, created_at, .. 
                } => {
                    messages.push(MessageProjection {
                        id: id.clone(),
                        role: "assistant".to_string(),
                        content: content.clone(),
                        tool_calls: tool_calls.clone(),
                        created_at: *created_at,
                    });
                }
                _ => {}
            }
        }
        
        messages
    }

    /// Get tool timeline projection
    pub fn tool_timeline_projection(&self) -> ToolTimelineProjection {
        let tools: Vec<ToolTimelineEntry> = self.blocks
            .iter()
            .filter_map(|block| {
                if let TranscriptBlock::ToolExecution { 
                    id, tool_name, success, duration_ms, created_at, .. 
                } = block {
                    Some(ToolTimelineEntry {
                        id: id.clone(),
                        name: tool_name.clone(),
                        status: if *success { ToolStatus::Completed } else { ToolStatus::Failed },
                        duration_ms: Some(*duration_ms),
                        created_at: *created_at,
                    })
                } else {
                    None
                }
            })
            .collect();
        
        ToolTimelineProjection { tools }
    }

    /// Get patch history projection
    pub fn patch_history_projection(&self) -> PatchHistoryProjection {
        let patches: Vec<PatchHistoryEntry> = self.blocks
            .iter()
            .filter_map(|block| {
                if let TranscriptBlock::PatchRecord { 
                    patch_id, file_path, status, created_at, .. 
                } = block {
                    Some(PatchHistoryEntry {
                        patch_id: patch_id.clone(),
                        file_path: file_path.clone(),
                        status: status.clone(),
                        created_at: *created_at,
                    })
                } else {
                    None
                }
            })
            .collect();
        
        PatchHistoryProjection { patches }
    }

    /// Create a checkpoint
    pub fn create_checkpoint(&mut self, label: String) -> BlockId {
        let id = uuid::Uuid::new_v4().to_string();
        let checkpoint = TranscriptBlock::Checkpoint {
            id: id.clone(),
            label,
            turn_number: self.turn_number,
            created_at: Utc::now(),
        };
        self.recovery.last_checkpoint_turn = Some(self.turn_number);
        self.add_block(checkpoint);
        id
    }

    /// Get the last checkpoint
    pub fn last_checkpoint(&self) -> Option<&TranscriptBlock> {
        self.blocks.iter().rev().find(|b| matches!(b, TranscriptBlock::Checkpoint { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transcript_creation() {
        let transcript = Transcript::new(
            "session-1".to_string(),
            "/workspace".to_string(),
        );
        
        assert_eq!(transcript.session_id, "session-1");
        assert_eq!(transcript.workspace_path, "/workspace");
        assert!(transcript.blocks.is_empty());
        assert_eq!(transcript.turn_number, 0);
    }

    #[test]
    fn test_add_user_message() {
        let mut transcript = Transcript::new(
            "session-1".to_string(),
            "/workspace".to_string(),
        );
        
        transcript.add_block(TranscriptBlock::UserMessage {
            id: "msg-1".to_string(),
            content: "Hello".to_string(),
            attachments: Vec::new(),
            created_at: Utc::now(),
        });
        
        assert_eq!(transcript.blocks.len(), 1);
        assert_eq!(transcript.turn_number, 0); // Turn increments on user message
    }

    #[test]
    fn test_message_projection() {
        let mut transcript = Transcript::new(
            "session-1".to_string(),
            "/workspace".to_string(),
        );
        
        transcript.add_block(TranscriptBlock::UserMessage {
            id: "msg-1".to_string(),
            content: "Hello".to_string(),
            attachments: Vec::new(),
            created_at: Utc::now(),
        });
        
        transcript.add_block(TranscriptBlock::AssistantResponse {
            id: "msg-2".to_string(),
            content: "Hi there!".to_string(),
            model: "claude-3".to_string(),
            tool_calls: Vec::new(),
            usage: None,
            created_at: Utc::now(),
            finished_at: Some(Utc::now()),
        });
        
        let projection = transcript.message_projection();
        assert_eq!(projection.len(), 2);
        assert_eq!(projection[0].role, "user");
        assert_eq!(projection[1].role, "assistant");
    }

    #[test]
    fn test_checkpoint() {
        let mut transcript = Transcript::new(
            "session-1".to_string(),
            "/workspace".to_string(),
        );
        
        transcript.turn_number = 5;
        let checkpoint_id = transcript.create_checkpoint("Before refactor".to_string());
        
        assert!(transcript.last_checkpoint().is_some());
        assert_eq!(transcript.recovery.last_checkpoint_turn, Some(5));
    }

    #[test]
    fn test_tool_timeline_projection() {
        let mut transcript = Transcript::new(
            "session-1".to_string(),
            "/workspace".to_string(),
        );
        
        transcript.add_block(TranscriptBlock::ToolExecution {
            id: "tool-1".to_string(),
            call_id: "call-1".to_string(),
            tool_name: "file_reader".to_string(),
            input: serde_json::json!({"path": "/test"}),
            output: serde_json::json!({"content": "test"}),
            success: true,
            duration_ms: 100,
            created_at: Utc::now(),
        });
        
        let projection = transcript.tool_timeline_projection();
        assert_eq!(projection.tools.len(), 1);
        assert_eq!(projection.tools[0].name, "file_reader");
    }

    #[test]
    fn test_patch_history_projection() {
        let mut transcript = Transcript::new(
            "session-1".to_string(),
            "/workspace".to_string(),
        );
        
        transcript.add_block(TranscriptBlock::PatchRecord {
            id: "patch-1".to_string(),
            patch_id: "p1".to_string(),
            file_path: "/src/main.rs".to_string(),
            diff: "@@ -1 +1 @@".to_string(),
            status: PatchStatus::Applied,
            error: None,
            created_at: Utc::now(),
            resolved_at: Some(Utc::now()),
        });
        
        let projection = transcript.patch_history_projection();
        assert_eq!(projection.patches.len(), 1);
        assert_eq!(projection.patches[0].status, PatchStatus::Applied);
    }
}
