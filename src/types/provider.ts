export interface ModelInfo {
  id: string
  name: string
  max_tokens: number
}

export interface ChatRequest {
  messages: Array<{ role: string; content: string }>
  tools?: ToolDefinition[]
  system?: string
  temperature?: number
  max_tokens?: number
}

export interface ToolDefinition {
  name: string
  description: string
  parameters: Record<string, unknown>
}

export type ChatStreamEvent =
  | { type: 'content_start' }
  | { type: 'content_delta'; delta: string }
  | { type: 'content_end' }
  | { type: 'tool_use'; tool: Record<string, unknown> }
  | { type: 'error'; error: string }
  | { type: 'done'; usage: UsageStats }

export interface UsageStats {
  input_tokens: number
  output_tokens: number
}
