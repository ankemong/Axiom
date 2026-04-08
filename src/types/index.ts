export type { Session, CreateSessionParams } from './session'
export type { Message, MessageRole, ToolCall, ToolResult } from './message'
export type { Workspace, FileNode } from './workspace'
export type { Tool, RiskLevel, ConfirmationRequest } from './tool'
export type {
  ChatRequest,
  ToolDefinition,
  ChatStreamEvent,
  UsageStats,
} from './provider'
export type { IpcCommand, IpcEvent } from './ipc'

// Re-export command-specific types from Rust-side responses
export interface FileContent {
  path: string
  content: string
}

export interface CommandResult {
  exit_code: number | null
  output: string
}

export interface AppConfig {
  model_provider: string
  openai_api_key_set: boolean
  anthropic_api_key_set: boolean
  workspace_path: string | null
  theme: string
  default_model: string | null
}

export interface ModelInfo {
  id: string
  name: string
  max_tokens: number
}

export interface FileInfo {
  name: string
  path: string
  is_directory: boolean
  size: number | null
}

export interface SearchResult {
  file_path: string
  line_number: number
  line_content: string
}

export interface DiffResult {
  old_path: string
  new_path: string
  hunks: DiffHunk[]
}

export interface DiffHunk {
  old_start: number
  new_start: number
  lines: DiffLine[]
}

export interface DiffLine {
  kind: 'context' | 'added' | 'removed'
  content: string
  line_number: number
}

// MCP Types
export type McpServerState = 'Stopped' | 'Starting' | 'Running' | 'Error'
export type McpRiskLevel = 'Low' | 'Medium' | 'High'

export interface McpServerConfig {
  id: string
  name: string
  command: string
  args: string[]
  env: Record<string, string>
  enabled: boolean
  timeout_seconds: number
  risk_level: McpRiskLevel
}

export interface McpServerInfo {
  id: string
  name: string
  enabled: boolean
  state: McpServerState
  last_error: string | null
}

export interface McpTool {
  name: string
  description: string
  inputSchema: Record<string, any>
}

export interface McpToolWithServer {
  server_id: string
  server_name: string
  tool: McpTool
  risk_level: McpRiskLevel
}

export interface McpContent {
  type: 'text' | 'image' | 'embedded_resource'
  text?: string
  data?: string
  mime_type?: string
  uri?: string
}

export interface McpToolCallRequest {
  server_id: string
  tool_name: string
  arguments: Record<string, any>
}

export interface McpToolCallResult {
  content: McpContent[]
  is_error: boolean
}

export interface AddMcpServerRequest {
  name: string
  command: string
  args: string[]
  env: Record<string, string>
  timeout_seconds?: number
  risk_level?: McpRiskLevel
}

// Environment Doctor Types
export type CheckStatus = 'Pass' | 'Warning' | 'Fail' | 'Skipped'
export type RepairActionType = 'Manual' | 'AutoFix' | 'Documentation' | 'InstallGuide'

export interface RepairAction {
  id: string
  name: string
  description: string
  action_type: RepairActionType
  command: string | null
  documentation_url: string | null
}

export interface EnvironmentCheck {
  id: string
  name: string
  description: string
  status: CheckStatus
  message: string | null
  fix_hint: string | null
  repair_actions: RepairAction[]
  severity: string
}

export interface EnvironmentDoctorReport {
  checks: EnvironmentCheck[]
  overall_status: CheckStatus
  actionable_issues: number
}

export interface OnboardingStatus {
  providers_configured: boolean
  workspace_selected: boolean
  environment_ready: boolean
  onboarding_completed: boolean
}

// Provider Health Types
export type ProviderStatus = 'Healthy' | 'Degraded' | 'Error' | 'Unknown'
export type ErrorType = 'Auth' | 'RateLimit' | 'Network' | 'ModelUnavailable' | 'Unknown'

export interface ProviderError {
  error_type: ErrorType
  message: string
  timestamp: string
}

export interface ProviderHealth {
  provider_name: string
  status: ProviderStatus
  last_connected: string | null
  last_error: ProviderError | null
  available_models: string[]
  selected_model: string | null
  recent_errors: ProviderError[]
}

export interface HealthCheckRequest {
  provider_name: string
}

export interface HealthCheckResponse {
  success: boolean
  status: ProviderStatus
  message: string | null
}
