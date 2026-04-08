/**
 * Transcript Types
 *
 * This module defines the transcript-oriented domain model for the frontend.
 * These types mirror the Rust definitions in src-tauri/src/transcript/mod.rs
 */

/** Unique identifier for a transcript block */
export type BlockId = string

/** Unique identifier for a session */
export type SessionId = string

/** Status of a patch proposal */
export type PatchStatus = 'proposed' | 'applied' | 'rejected' | 'conflict'

/** Preview state */
export type PreviewState = 'idle' | 'starting' | 'running' | 'building' | 'error' | 'stopped'

/** Diagnostic severity */
export type DiagnosticSeverity = 'info' | 'warning' | 'error'

/** A complete transcript for a conversation session */
export interface Transcript {
  session_id: SessionId
  workspace_path: string
  name?: string
  blocks: TranscriptBlock[]
  turn_number: number
  recovery: RecoveryMetadata
  created_at: string
  updated_at: string
}

/** A single block in the transcript */
export type TranscriptBlock =
  | { block_type: 'user_message'; id: BlockId; content: string; attachments: Attachment[]; created_at: string }
  | { block_type: 'assistant_response'; id: BlockId; content: string; model: string; tool_calls: ToolCallRecord[]; usage?: UsageRecord; created_at: string; finished_at?: string }
  | { block_type: 'tool_execution'; id: BlockId; call_id: string; tool_name: string; input: unknown; output: unknown; success: boolean; duration_ms: number; created_at: string }
  | { block_type: 'patch_record'; id: BlockId; patch_id: string; file_path: string; diff: string; status: PatchStatus; error?: string; created_at: string; resolved_at?: string }
  | { block_type: 'preview_snapshot'; id: BlockId; session_id: string; state: PreviewState; url?: string; port?: number; created_at: string }
  | { block_type: 'diagnostic_record'; id: BlockId; category: string; severity: DiagnosticSeverity; message: string; recoverable: boolean; created_at: string }
  | { block_type: 'checkpoint'; id: BlockId; label: string; turn_number: number; created_at: string }

/** File attachment in a user message */
export interface Attachment {
  path: string
  content_type: string
  size_bytes: number
}

/** Record of a tool call from the assistant */
export interface ToolCallRecord {
  id: string
  name: string
  input: unknown
}

/** Token usage record */
export interface UsageRecord {
  input_tokens: number
  output_tokens: number
  model: string
}

/** Recovery metadata for session resumption */
export interface RecoveryMetadata {
  last_checkpoint_turn?: number
  autosave_enabled: boolean
  last_autosave?: string
  pending_operations: PendingOperation[]
  restorable_state: Record<string, unknown>
}

/** An operation that was in progress when the session was interrupted */
export interface PendingOperation {
  operation_id: string
  operation_type: PendingOperationType
  started_at: string
  data: unknown
}

/** Types of pending operations */
export type PendingOperationType = 'tool_execution' | 'patch_apply' | 'preview_start' | 'model_request'

// ============================================================================
// Projections for frontend UI
// ============================================================================

/** Message projection for the message list UI */
export interface MessageProjection {
  id: string
  role: string
  content: string
  tool_calls: ToolCallRecord[]
  created_at: string
}

/** Tool timeline projection for the tool status UI */
export interface ToolTimelineProjection {
  tools: ToolTimelineEntry[]
}

export interface ToolTimelineEntry {
  id: string
  name: string
  status: ToolStatus
  duration_ms?: number
  created_at: string
}

export type ToolStatus = 'pending' | 'running' | 'completed' | 'failed'

/** Patch history projection for the patch panel UI */
export interface PatchHistoryProjection {
  patches: PatchHistoryEntry[]
}

export interface PatchHistoryEntry {
  patch_id: string
  file_path: string
  status: PatchStatus
  created_at: string
}

/** Transcript summary for listing */
export interface TranscriptSummary {
  session_id: SessionId
  workspace_path: string
  name?: string
  turn_number: number
  created_at: string
  updated_at: string
}

// ============================================================================
// Helper functions
// ============================================================================

/**
 * Extract message projection from transcript blocks
 */
export function extractMessageProjection(blocks: TranscriptBlock[]): MessageProjection[] {
  const messages: MessageProjection[] = []
  
  for (const block of blocks) {
    if (block.block_type === 'user_message') {
      messages.push({
        id: block.id,
        role: 'user',
        content: block.content,
        tool_calls: [],
        created_at: block.created_at,
      })
    } else if (block.block_type === 'assistant_response') {
      messages.push({
        id: block.id,
        role: 'assistant',
        content: block.content,
        tool_calls: block.tool_calls,
        created_at: block.created_at,
      })
    }
  }
  
  return messages
}

/**
 * Extract tool timeline from transcript blocks
 */
export function extractToolTimeline(blocks: TranscriptBlock[]): ToolTimelineEntry[] {
  const tools: ToolTimelineEntry[] = []
  
  for (const block of blocks) {
    if (block.block_type === 'tool_execution') {
      tools.push({
        id: block.id,
        name: block.tool_name,
        status: block.success ? 'completed' : 'failed',
        duration_ms: block.duration_ms,
        created_at: block.created_at,
      })
    }
  }
  
  return tools
}

/**
 * Extract patch history from transcript blocks
 */
export function extractPatchHistory(blocks: TranscriptBlock[]): PatchHistoryEntry[] {
  const patches: PatchHistoryEntry[] = []
  
  for (const block of blocks) {
    if (block.block_type === 'patch_record') {
      patches.push({
        patch_id: block.patch_id,
        file_path: block.file_path,
        status: block.status,
        created_at: block.created_at,
      })
    }
  }
  
  return patches
}
