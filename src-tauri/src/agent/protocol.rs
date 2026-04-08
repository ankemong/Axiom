//! Runtime Event Protocol
//!
//! This module defines the canonical event schema for communication between
//! the Rust backend and the TypeScript frontend. The protocol is versioned
//! to ensure compatibility during updates.
//!
//! ## Version Compatibility
//!
//! - Version 1: Initial protocol with core events
//!
//! ## Event Categories
//!
//! 1. **Conversation Events**: text_delta, tool_use, tool_result, turn_complete, turn_cancelled, error
//! 2. **Patch Events**: patch_proposal, patch_applied, patch_rejected
//! 3. **Preview Events**: preview_state_change, preview_log
//! 4. **Session Events**: session_event
//! 5. **Diagnostic Events**: diagnostic, usage_update
//! 6. **MCP Events**: mcp_server_state_change, tool_catalog_update

use serde::{Deserialize, Serialize};

/// Current protocol version
pub const PROTOCOL_VERSION: u32 = 1;

/// Wrapper for all events with version information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    /// Protocol version for compatibility checking
    pub version: u32,
    /// The actual event payload
    pub event: AgentEvent,
}

impl EventEnvelope {
    pub fn new(event: AgentEvent) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            event,
        }
    }
}

/// Events emitted by the agent runtime during a conversation turn.
///
/// This enum must be kept in sync with the TypeScript definition in
/// `src/types/ipc.ts` - AgentEvent type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    // === Conversation Events ===
    
    /// Text content chunk from the model
    TextDelta {
        delta: String,
    },
    
    /// Model wants to use a tool
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    
    /// Tool execution result
    ToolResult {
        id: String,
        output: String,
        success: bool,
    },
    
    /// Conversation turn is complete
    TurnComplete {
        model: String,
        usage: Option<UsageInfo>,
    },
    
    /// Turn was cancelled by user or system
    TurnCancelled,
    
    /// Error occurred during execution
    Error {
        message: String,
    },

    // === Patch Events ===
    
    /// Patch proposal from the model
    PatchProposal {
        patch_id: String,
        file_path: String,
        diff: String,
        status: String,
    },
    
    /// Patch was successfully applied
    PatchApplied {
        patch_id: String,
        file_path: String,
        success: bool,
        error: Option<String>,
    },
    
    /// Patch was rejected by user
    PatchRejected {
        patch_id: String,
        file_path: String,
        reason: Option<String>,
    },

    // === Preview Events ===
    
    /// Preview state changed
    PreviewStateChange {
        state: String,
        url: Option<String>,
        port: Option<u16>,
        message: Option<String>,
    },
    
    /// Preview log entry
    PreviewLog {
        session_id: String,
        stream: String,
        content: String,
        timestamp: String,
    },

    // === Session Events ===
    
    /// Session lifecycle event
    SessionEvent {
        session_id: String,
        action: String,
        details: Option<serde_json::Value>,
    },

    // === Diagnostic Events ===
    
    /// Diagnostic or environment issue
    Diagnostic {
        category: String,
        severity: String,
        message: String,
        recoverable: bool,
    },
    
    /// Usage and telemetry update
    UsageUpdate {
        input_tokens: u32,
        output_tokens: u32,
        model: String,
        cost_estimate: Option<f64>,
    },

    // === MCP Events ===
    
    /// MCP server state changed
    McpServerStateChange {
        server_id: String,
        server_name: String,
        state: String,
    },
    
    /// Tool catalog updated (tool added/removed)
    ToolCatalogUpdate {
        tool_name: String,
        source: String,
        action: String,
    },
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageInfo {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

/// Payload structure for events sent to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentEventPayload {
    /// Conversation/session ID this event belongs to
    pub conversation_id: String,
    /// The event envelope with version info
    #[serde(flatten)]
    pub envelope: EventEnvelope,
}

impl AgentEventPayload {
    pub fn new(conversation_id: String, event: AgentEvent) -> Self {
        Self {
            conversation_id,
            envelope: EventEnvelope::new(event),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_serialization() {
        let event = AgentEvent::TextDelta {
            delta: "Hello".to_string(),
        };
        let envelope = EventEnvelope::new(event);
        let json = serde_json::to_string(&envelope).unwrap();
        
        assert!(json.contains("\"version\":1"));
        assert!(json.contains("\"type\":\"text_delta\""));
        assert!(json.contains("\"delta\":\"Hello\""));
    }

    #[test]
    fn test_event_deserialization() {
        let json = r#"{"version":1,"type":"text_delta","delta":"Hello"}"#;
        let envelope: EventEnvelope = serde_json::from_str(json).unwrap();
        
        assert_eq!(envelope.version, PROTOCOL_VERSION);
        match envelope.event {
            AgentEvent::TextDelta { delta } => assert_eq!(delta, "Hello"),
            _ => panic!("Wrong event type"),
        }
    }

    #[test]
    fn test_payload_serialization() {
        let payload = AgentEventPayload::new(
            "conv-123".to_string(),
            AgentEvent::TurnComplete {
                model: "claude-3".to_string(),
                usage: Some(UsageInfo {
                    input_tokens: 100,
                    output_tokens: 50,
                }),
            },
        );
        
        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("\"conversation_id\":\"conv-123\""));
        assert!(json.contains("\"version\":1"));
        assert!(json.contains("\"type\":\"turn_complete\""));
    }

    #[test]
    fn test_all_event_types_serialize() {
        // Ensure all event types can be serialized
        let events = vec![
            AgentEvent::TextDelta { delta: "test".into() },
            AgentEvent::ToolUse { id: "1".into(), name: "tool".into(), input: serde_json::json!({}) },
            AgentEvent::ToolResult { id: "1".into(), output: "ok".into(), success: true },
            AgentEvent::TurnComplete { model: "test".into(), usage: None },
            AgentEvent::TurnCancelled,
            AgentEvent::Error { message: "err".into() },
            AgentEvent::PatchProposal { patch_id: "p1".into(), file_path: "/f".into(), diff: "".into(), status: "pending".into() },
            AgentEvent::PatchApplied { patch_id: "p1".into(), file_path: "/f".into(), success: true, error: None },
            AgentEvent::PatchRejected { patch_id: "p1".into(), file_path: "/f".into(), reason: None },
            AgentEvent::PreviewStateChange { state: "running".into(), url: None, port: None, message: None },
            AgentEvent::PreviewLog { session_id: "s1".into(), stream: "stdout".into(), content: "log".into(), timestamp: "2024-01-01T00:00:00Z".into() },
            AgentEvent::SessionEvent { session_id: "s1".into(), action: "start".into(), details: None },
            AgentEvent::Diagnostic { category: "test".into(), severity: "warning".into(), message: "msg".into(), recoverable: true },
            AgentEvent::UsageUpdate { input_tokens: 1, output_tokens: 1, model: "test".into(), cost_estimate: None },
            AgentEvent::McpServerStateChange { server_id: "m1".into(), server_name: "mcp".into(), state: "running".into() },
            AgentEvent::ToolCatalogUpdate { tool_name: "t1".into(), source: "mcp".into(), action: "add".into() },
        ];
        
        for event in events {
            let envelope = EventEnvelope::new(event);
            let json = serde_json::to_string(&envelope).unwrap();
            assert!(json.contains("\"version\":1"));
            assert!(json.contains("\"type\":"));
        }
    }
}
