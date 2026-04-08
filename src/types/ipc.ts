/**
 * Runtime Event Protocol
 *
 * This module defines the canonical event schema for communication between
 * the Rust backend and the TypeScript frontend. The protocol is versioned
 * to ensure compatibility during updates.
 *
 * ## Version Compatibility
 *
 * - Version 1: Initial protocol with core events
 *
 * ## Event Categories
 *
 * 1. **Conversation Events**: text_delta, tool_use, tool_result, turn_complete, turn_cancelled, error
 * 2. **Patch Events**: patch_proposal, patch_applied, patch_rejected
 * 3. **Preview Events**: preview_state_change, preview_log
 * 4. **Session Events**: session_event
 * 5. **Diagnostic Events**: diagnostic, usage_update
 * 6. **MCP Events**: mcp_server_state_change, tool_catalog_update
 */

/** Current protocol version - must match Rust PROTOCOL_VERSION */
export const PROTOCOL_VERSION = 1 as const

/**
 * Events emitted by the agent runtime during a conversation turn.
 *
 * This type must be kept in sync with the Rust definition in
 * `src-tauri/src/agent/protocol.rs` - AgentEvent enum.
 */
export type AgentEvent =
  // === Conversation Events ===
  | { type: 'text_delta'; delta: string }
  | { type: 'tool_use'; id: string; name: string; input: unknown }
  | { type: 'tool_result'; id: string; output: string; success: boolean }
  | { type: 'turn_complete'; model: string; usage?: UsageInfo }
  | { type: 'turn_cancelled' }
  | { type: 'error'; message: string }

  // === Patch Events ===
  | { type: 'patch_proposal'; patch_id: string; file_path: string; diff: string; status: string }
  | { type: 'patch_applied'; patch_id: string; file_path: string; success: boolean; error?: string }
  | { type: 'patch_rejected'; patch_id: string; file_path: string; reason?: string }

  // === Preview Events ===
  | { type: 'preview_state_change'; state: string; url?: string; port?: number; message?: string }
  | { type: 'preview_log'; session_id: string; stream: string; content: string; timestamp: string }

  // === Session Events ===
  | { type: 'session_event'; session_id: string; action: string; details?: unknown }

  // === Diagnostic Events ===
  | { type: 'diagnostic'; category: string; severity: string; message: string; recoverable: boolean }
  | { type: 'usage_update'; input_tokens: number; output_tokens: number; model: string; cost_estimate?: number }

  // === MCP Events ===
  | { type: 'mcp_server_state_change'; server_id: string; server_name: string; state: string }
  | { type: 'tool_catalog_update'; tool_name: string; source: string; action: string }

/**
 * Token usage information
 */
export interface UsageInfo {
  input_tokens: number
  output_tokens: number
}

/**
 * Payload structure for events sent from backend.
 * Contains conversation ID, version, and the event data.
 */
export interface AgentEventMessage {
  /** Conversation/session ID this event belongs to */
  conversation_id: string
  /** Protocol version for compatibility checking */
  version: number
  /** The event type (discriminated union discriminator) */
  type: AgentEvent['type']
  /** Event-specific fields - these vary based on type */
  [key: string]: unknown
}

/**
 * Type guard to check if an event payload has a valid version
 */
export function isValidProtocolVersion(payload: { version?: unknown }): boolean {
  return typeof payload.version === 'number' && payload.version <= PROTOCOL_VERSION
}

/**
 * Extract the typed event from an AgentEventMessage.
 * Use this to get proper typing for the event data.
 */
export function extractEvent(payload: AgentEventMessage): AgentEvent {
  // The payload contains all event fields at the top level
  // We just need to cast it properly based on the type discriminator
  return payload as unknown as AgentEvent
}

/**
 * Type guard for specific event types
 */
export function isTextDeltaEvent(event: AgentEvent): event is AgentEvent & { type: 'text_delta' } {
  return event.type === 'text_delta'
}

export function isToolUseEvent(event: AgentEvent): event is AgentEvent & { type: 'tool_use' } {
  return event.type === 'tool_use'
}

export function isToolResultEvent(event: AgentEvent): event is AgentEvent & { type: 'tool_result' } {
  return event.type === 'tool_result'
}

export function isTurnCompleteEvent(event: AgentEvent): event is AgentEvent & { type: 'turn_complete' } {
  return event.type === 'turn_complete'
}

export function isErrorEvent(event: AgentEvent): event is AgentEvent & { type: 'error' } {
  return event.type === 'error'
}

export function isUsageUpdateEvent(event: AgentEvent): event is AgentEvent & { type: 'usage_update' } {
  return event.type === 'usage_update'
}

export function isDiagnosticEvent(event: AgentEvent): event is AgentEvent & { type: 'diagnostic' } {
  return event.type === 'diagnostic'
}

/**
 * IPC commands available in the application
 */
export type IpcCommand =
  | 'read_file'
  | 'list_files'
  | 'write_file'
  | 'execute_command'
  | 'cancel_command'
  | 'create_session'
  | 'list_sessions'
  | 'get_config'
  | 'set_config'
  | 'send_agent_message'
  | 'cancel_agent_turn'
  | 'clear_agent_runtime'

/**
 * IPC events available in the application
 */
export type IpcEvent = 'command_output' | 'tool_status' | 'session_update' | 'agent_event'
