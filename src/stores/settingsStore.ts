import { create } from 'zustand'
import type { ModelInfo, McpServerInfo, McpToolWithServer } from '../types'

interface SettingsState {
  theme: 'light' | 'dark'
  modelProvider: string
  openaiApiKeySet: boolean
  anthropicApiKeySet: boolean
  defaultModel: string | null
  availableModels: ModelInfo[]
  isLoading: boolean
  // MCP state
  mcpServers: McpServerInfo[]
  mcpTools: McpToolWithServer[]
  mcpIsLoading: boolean

  setTheme: (theme: 'light' | 'dark') => void
  setModelProvider: (provider: string) => void
  setOpenaiApiKeySet: (set: boolean) => void
  setAnthropicApiKeySet: (set: boolean) => void
  setDefaultModel: (model: string | null) => void
  setAvailableModels: (models: ModelInfo[]) => void
  setIsLoading: (loading: boolean) => void
  // MCP actions
  setMcpServers: (servers: McpServerInfo[]) => void
  setMcpTools: (tools: McpToolWithServer[]) => void
  setMcpIsLoading: (loading: boolean) => void
}

export const useSettingsStore = create<SettingsState>((set) => ({
  theme: 'dark',
  modelProvider: 'anthropic',
  openaiApiKeySet: false,
  anthropicApiKeySet: false,
  defaultModel: null,
  availableModels: [],
  isLoading: false,
  mcpServers: [],
  mcpTools: [],
  mcpIsLoading: false,

  setTheme: (theme) => set({ theme }),
  setModelProvider: (provider) => set({ modelProvider: provider }),
  setOpenaiApiKeySet: (openaiApiKeySet) => set({ openaiApiKeySet }),
  setAnthropicApiKeySet: (anthropicApiKeySet) => set({ anthropicApiKeySet }),
  setDefaultModel: (defaultModel) => set({ defaultModel }),
  setAvailableModels: (availableModels) => set({ availableModels }),
  setIsLoading: (isLoading) => set({ isLoading }),
  setMcpServers: (mcpServers) => set({ mcpServers }),
  setMcpTools: (mcpTools) => set({ mcpTools }),
  setMcpIsLoading: (mcpIsLoading) => set({ mcpIsLoading }),
}))
