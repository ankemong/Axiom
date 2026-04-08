import { create } from 'zustand'
import type { Message } from '../types/message'
import type { AgentEvent } from '../types/ipc'

// Tool call information for timeline rendering
export interface ToolCallInfo {
  id: string
  name: string
  input: unknown
  output?: string
  success?: boolean
  status: 'pending' | 'running' | 'completed' | 'failed'
}

// Patch information for timeline rendering
export interface PatchInfo {
  patchId: string
  filePath: string
  diff: string
  status: 'proposed' | 'applied' | 'rejected'
  error?: string
}

// Preview state projection
export interface PreviewStatus {
  status: 'idle' | 'starting' | 'running' | 'error' | 'stopped'
  url: string | null
  port: number | null
  logs: string[]
}

// Usage telemetry
export interface UsageInfo {
  input_tokens: number
  output_tokens: number
  model: string
  cost_estimate?: number
}

// Diagnostic info
export interface DiagnosticInfo {
  category: string
  severity: 'info' | 'warning' | 'error'
  message: string
  recoverable: boolean
}

// Log limit constant
const LOG_LIMIT = 500

interface RuntimeState {
  // Core conversation state - single source of truth
  messages: Message[]
  isStreaming: boolean
  isLoading: boolean
  currentTurnId: string | null
  error: string | null

  // Tool execution tracking (for timeline rendering)
  activeToolCalls: Map<string, ToolCallInfo>

  // Patch tracking
  pendingPatches: Map<string, PatchInfo>

  // Telemetry
  usage: UsageInfo | null

  // Preview state projection
  previewStatus: PreviewStatus

  // Diagnostics
  diagnostics: DiagnosticInfo[]

  // MCP server states
  mcpServerStates: Map<string, { name: string; state: string }>

  // Methods - message management
  setMessages: (messages: Message[]) => void
  addMessage: (message: Message) => void
  updateLastMessage: (content: string) => void
  appendToLastMessage: (delta: string) => void
  setStreaming: (streaming: boolean) => void
  setLoading: (loading: boolean) => void
  setError: (error: string | null) => void
  clearMessages: () => void

  // Event handlers - unified processing for all runtime events
  handleAgentEvent: (event: AgentEvent) => void
  handlePreviewEvent: (event: Partial<PreviewStatus>) => void

  // Tool management
  addToolCall: (id: string, name: string, input: unknown) => void
  updateToolResult: (id: string, output: string, success: boolean) => void
  clearToolCalls: () => void

  // Patch management
  addPatch: (patchId: string, filePath: string, diff: string, status: string) => void
  updatePatchStatus: (patchId: string, status: 'applied' | 'rejected', error?: string) => void
  clearPatches: () => void

  // Reset
  reset: () => void
}

const initialPreviewStatus: PreviewStatus = {
  status: 'idle',
  url: null,
  port: null,
  logs: [],
}

export const useRuntimeStore = create<RuntimeState>()((set, get) => ({
  messages: [],
  isStreaming: false,
  isLoading: false,
  currentTurnId: null,
  error: null,
  activeToolCalls: new Map(),
  pendingPatches: new Map(),
  usage: null,
  previewStatus: initialPreviewStatus,
  diagnostics: [],
  mcpServerStates: new Map(),

  // Message management
  setMessages: (messages) =>
    set({ messages }),

  addMessage: (message) =>
    set((state) => ({ messages: [...state.messages, message] })),

  updateLastMessage: (content) =>
    set((state) => {
      const messages = [...state.messages]
      const lastMessage = messages[messages.length - 1]
      if (lastMessage) {
        messages[messages.length - 1] = { ...lastMessage, content }
      }
      return { messages }
    }),

  // High-performance append for streaming text
  appendToLastMessage: (delta) =>
    set((state) => {
      const messages = [...state.messages]
      const lastMessage = messages[messages.length - 1]
      if (lastMessage && lastMessage.role === 'assistant') {
        messages[messages.length - 1] = { 
          ...lastMessage, 
          content: lastMessage.content + delta 
        }
      }
      return { messages }
    }),

  setStreaming: (streaming) =>
    set({ isStreaming: streaming }),

  setLoading: (loading) =>
    set({ isLoading: loading }),

  setError: (error) =>
    set({ error }),

  clearMessages: () =>
    set({ 
      messages: [], 
      activeToolCalls: new Map(), 
      pendingPatches: new Map() 
    }),

  // Unified event handler
  handleAgentEvent: (event) => {
    const state = get()
    switch (event.type) {
      // High-frequency event - optimized path
      case 'text_delta': {
        const messages = [...state.messages]
        const lastMessage = messages[messages.length - 1]
        if (lastMessage && lastMessage.role === 'assistant') {
          messages[messages.length - 1] = { 
            ...lastMessage, 
            content: lastMessage.content + event.delta 
          }
        }
        set({ messages })
        break
      }

      case 'tool_use': {
        get().addToolCall(event.id, event.name, event.input)
        break
      }

      case 'tool_result': {
        get().updateToolResult(event.id, event.output, event.success)
        break
      }

      case 'turn_complete': {
        set((state) => ({
          isStreaming: false,
          currentTurnId: null,
          usage: event.usage ? {
            input_tokens: event.usage.input_tokens,
            output_tokens: event.usage.output_tokens,
            model: event.model,
          } : null
        }))
        break
      }

      case 'turn_cancelled': {
        set({
          isStreaming: false,
          currentTurnId: null
        })
        break
      }

      case 'error': {
        set({
          isStreaming: false,
          currentTurnId: null,
          error: event.message
        })
        break
      }

      case 'patch_proposal': {
        get().addPatch(event.patch_id, event.file_path, event.diff, event.status)
        break
      }

      case 'patch_applied': {
        get().updatePatchStatus(event.patch_id, 'applied', event.error || undefined)
        break
      }

      case 'patch_rejected': {
        get().updatePatchStatus(event.patch_id, 'rejected', event.reason || undefined)
        break
      }

      case 'preview_state_change': {
        set((state) => ({
          previewStatus: {
            ...state.previewStatus,
            status: event.state as PreviewStatus['status'],
            url: event.url !== undefined ? event.url : state.previewStatus.url,
            port: event.port !== undefined ? event.port : state.previewStatus.port
          }
        }))
        break
      }

      case 'preview_log': {
        set((state) => {
          const logEntry = `[${event.stream}] ${event.content}`
          let logs = [...state.previewStatus.logs, logEntry]
          if (logs.length > LOG_LIMIT) {
            logs = logs.slice(-LOG_LIMIT)
          }
          return {
            previewStatus: {
              ...state.previewStatus,
              logs
            }
          }
        })
        break
      }

      case 'usage_update': {
        set({
          usage: {
            input_tokens: event.input_tokens,
            output_tokens: event.output_tokens,
            model: event.model,
            cost_estimate: event.cost_estimate,
          }
        })
        break
      }

      case 'diagnostic': {
        set((state) => {
          let diagnostics = [...state.diagnostics]
          const index = diagnostics.findIndex((d: DiagnosticInfo) => d.category === event.category)
          if (index >= 0) {
            diagnostics = diagnostics.filter((_, i) => i !== index)
          }
          diagnostics.push({
            category: event.category,
            severity: event.severity as DiagnosticInfo['severity'],
            message: event.message,
            recoverable: event.recoverable,
          })
          return { diagnostics }
        })
        break
      }

      case 'mcp_server_state_change': {
        set((state) => {
          const mcpServerStates = new Map(state.mcpServerStates)
          mcpServerStates.set(event.server_id, {
            name: event.server_name,
            state: event.state,
          })
          return { mcpServerStates }
        })
        break
      }

      case 'tool_catalog_update': {
        console.log('Tool catalog update:', event.tool_name, event.action, 'from', event.source)
        break
      }

      case 'session_event': {
        console.log('Session event:', event.session_id, event.action, event.details)
        break
      }
    }
  },

  handlePreviewEvent: (event) =>
    set((state) => ({
      previewStatus: { ...state.previewStatus, ...event }
    })),

  // Tool management
  addToolCall: (id, name, input) =>
    set((state) => {
      const activeToolCalls = new Map(state.activeToolCalls)
      activeToolCalls.set(id, { id, name, input, status: 'running' })
      return { activeToolCalls }
    }),

  updateToolResult: (id, output, success) =>
    set((state) => {
      const activeToolCalls = new Map(state.activeToolCalls)
      const toolCall = activeToolCalls.get(id)
      if (toolCall) {
        activeToolCalls.set(id, {
          ...toolCall,
          output,
          success,
          status: success ? 'completed' : 'failed'
        })
      }
      return { activeToolCalls }
    }),

  clearToolCalls: () =>
    set({ activeToolCalls: new Map() }),

  // Patch management
  addPatch: (patchId, filePath, diff, status) =>
    set((state) => {
      const pendingPatches = new Map(state.pendingPatches)
      pendingPatches.set(patchId, {
        patchId,
        filePath,
        diff,
        status: status as PatchInfo['status'],
      })
      return { pendingPatches }
    }),

  updatePatchStatus: (patchId, status, error) =>
    set((state) => {
      const pendingPatches = new Map(state.pendingPatches)
      const patch = pendingPatches.get(patchId)
      if (patch) {
        pendingPatches.set(patchId, {
          ...patch,
          status,
          error
        })
      }
      return { pendingPatches }
    }),

  clearPatches: () =>
    set({ pendingPatches: new Map() }),

  reset: () =>
    set({
      messages: [],
      isStreaming: false,
      isLoading: false,
      currentTurnId: null,
      error: null,
      activeToolCalls: new Map(),
      pendingPatches: new Map(),
      usage: null,
      diagnostics: [],
    }),
}))

// Export selectors for common use cases
export const selectMessages = (state: RuntimeState) => state.messages
export const selectIsStreaming = (state: RuntimeState) => state.isStreaming
export const selectPreviewStatus = (state: RuntimeState) => state.previewStatus
export const selectUsage = (state: RuntimeState) => state.usage
export const selectToolCalls = (state: RuntimeState) => state.activeToolCalls
export const selectPatches = (state: RuntimeState) => state.pendingPatches
export const selectDiagnostics = (state: RuntimeState) => state.diagnostics
