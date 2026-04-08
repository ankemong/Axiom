export type RiskLevel = 'low' | 'medium' | 'high'

export interface Tool {
  name: string
  description: string
  parameters: Record<string, unknown>
  risk_level: RiskLevel
}

export interface ToolResult {
  success: boolean
  data?: unknown
  error?: string
  confirmation?: ConfirmationRequest
}

export interface ConfirmationRequest {
  type: 'file_edit' | 'command_execute'
  preview: string
  risk_note?: string
}

/**
 * Tool input type mappings.
 * Maps tool names to their expected input types.
 */
export interface ToolInputMap {
  // File operations
  read_file: { path: string }
  write_file: { path: string; content: string }
  edit_file: { path: string; old_text: string; new_text: string }
  delete_file: { path: string }
  list_files: { path: string; recursive?: boolean }
  copy_file: { source: string; destination: string }
  move_file: { source: string; destination: string }

  // Search operations
  search_files: { pattern: string; path?: string }
  search_in_file: { path: string; pattern: string }

  // Command execution
  execute_command: { command: string; args?: string[]; cwd?: string }
  cancel_command: { command_id: string }

  // Git operations
  git_status: { cwd?: string }
  git_diff: { cwd?: string; staged?: boolean }
  git_commit: { message: string; cwd?: string }
  git_log: { cwd?: string; limit?: number }

  // Code analysis
  list_code_symbols: { path: string }
  get_diagnostics: { path?: string }

  // Terminal operations
  run_in_terminal: { command: string; cwd?: string }

  // Web operations
  web_fetch: { url: string }
  web_search: { query: string }

  // Agent operations
  ask_question: { question: string; context?: string }
  plan_task: { description: string }

  // Session operations
  create_session: { name?: string; workspace_path?: string }
  switch_session: { session_id: string }
  delete_session: { session_id: string }

  // MCP operations
  mcp_tool_call: { server_id: string; tool_name: string; arguments: Record<string, unknown> }
}

/**
 * All known tool names.
 */
export type ToolName = keyof ToolInputMap

/**
 * Get the input type for a specific tool.
 */
export type ToolInput<T extends ToolName> = ToolInputMap[T]

/**
 * List of all known tool names (for runtime checks).
 */
const KNOWN_TOOLS: Set<string> = new Set([
  // File operations
  'read_file',
  'write_file',
  'edit_file',
  'delete_file',
  'list_files',
  'copy_file',
  'move_file',
  // Search operations
  'search_files',
  'search_in_file',
  // Command execution
  'execute_command',
  'cancel_command',
  // Git operations
  'git_status',
  'git_diff',
  'git_commit',
  'git_log',
  // Code analysis
  'list_code_symbols',
  'get_diagnostics',
  // Terminal operations
  'run_in_terminal',
  // Web operations
  'web_fetch',
  'web_search',
  // Agent operations
  'ask_question',
  'plan_task',
  // Session operations
  'create_session',
  'switch_session',
  'delete_session',
  // MCP operations
  'mcp_tool_call',
])

/**
 * Type guard to check if a string is a known tool name.
 */
export function isKnownTool(name: string): name is ToolName {
  return KNOWN_TOOLS.has(name)
}

/**
 * Type guard for file edit tools.
 */
export function isFileEditTool(name: string): name is 'write_file' | 'edit_file' {
  return name === 'write_file' || name === 'edit_file'
}

/**
 * Type guard for file operation tools.
 */
export function isFileOperationTool(
  name: string
): name is 'read_file' | 'write_file' | 'edit_file' | 'delete_file' | 'list_files' {
  return ['read_file', 'write_file', 'edit_file', 'delete_file', 'list_files'].includes(name)
}

/**
 * Type guard for command execution tools.
 */
export function isCommandTool(name: string): name is 'execute_command' | 'run_in_terminal' {
  return name === 'execute_command' || name === 'run_in_terminal'
}

/**
 * Check if an unknown input has a path property.
 */
export function hasPathProperty(input: unknown): input is { path: string } {
  return typeof input === 'object' && input !== null && 'path' in input
}

/**
 * Check if an unknown input has a command property.
 */
export function hasCommandProperty(input: unknown): input is { command: string } {
  return typeof input === 'object' && input !== null && 'command' in input
}

/**
 * Safely extract file path from tool input.
 */
export function extractFilePath(input: unknown): string | null {
  if (hasPathProperty(input)) {
    return input.path
  }
  return null
}

/**
 * Safely extract command from tool input.
 */
export function extractCommand(input: unknown): string | null {
  if (hasCommandProperty(input)) {
    return input.command
  }
  return null
}
