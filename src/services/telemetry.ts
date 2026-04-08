import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

// Provider health status
export interface ProviderHealth {
  provider: string
  is_healthy: boolean
  last_check: string | null
  error: string | null
  response_time_ms: number | null
}

// Background task status
export interface BackgroundTask {
  id: string
  name: string
  status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled'
  progress?: number
  started_at: string
  completed_at?: string
  error?: string
}

// MCP server status
export interface McpServerStatus {
  id: string
  name: string
  state: 'starting' | 'running' | 'stopped' | 'error'
  tools_count?: number
  error?: string
}

// Connection status
export type ConnectionStatus = 'connected' | 'connecting' | 'disconnected' | 'error'

// Aggregated telemetry for status bar
export interface TelemetrySnapshot {
  // Provider
  providerHealth: ProviderHealth | null
  
  // Usage
  totalInputTokens: number
  totalOutputTokens: number
  estimatedCost: number
  
  // Connection
  connectionStatus: ConnectionStatus
  lastHeartbeat: string | null
  
  // MCP
  mcpServers: McpServerStatus[]
  activeMcpTools: number
  
  // Background tasks
  activeTasks: BackgroundTask[]
  
  // Preview
  previewStatus: {
    status: string
    target: string | null
    url: string | null
  }
  
  // Timestamp
  timestamp: string
}

// Telemetry store using Zustand
import { create } from 'zustand'

interface TelemetryState {
  snapshot: TelemetrySnapshot | null
  isPolling: boolean
  lastUpdate: string | null
  
  // Actions
  updateProviderHealth: (health: ProviderHealth) => void
  updateConnectionStatus: (status: ConnectionStatus) => void
  updateMcpServers: (servers: McpServerStatus[]) => void
  updateActiveTasks: (tasks: BackgroundTask[]) => void
  updatePreviewStatus: (status: { status: string; target: string | null; url: string | null }) => void
  updateUsage: (inputTokens: number, outputTokens: number, cost: number) => void
  
  // Full snapshot update
  setSnapshot: (snapshot: TelemetrySnapshot) => void
  
  // Polling control
  startPolling: () => void
  stopPolling: () => void
  
  reset: () => void
}

const initialSnapshot: TelemetrySnapshot = {
  providerHealth: null,
  totalInputTokens: 0,
  totalOutputTokens: 0,
  estimatedCost: 0,
  connectionStatus: 'disconnected',
  lastHeartbeat: null,
  mcpServers: [],
  activeMcpTools: 0,
  activeTasks: [],
  previewStatus: { status: 'idle', target: null, url: null },
  timestamp: new Date().toISOString(),
}

export const useTelemetryStore = create<TelemetryState>()((set) => ({
  snapshot: initialSnapshot,
  isPolling: false,
  lastUpdate: null,
  
  updateProviderHealth: (health) =>
    set((state) => ({
      snapshot: state.snapshot ? {
        ...state.snapshot,
        providerHealth: health,
        timestamp: new Date().toISOString()
      } : state.snapshot
    })),
  
  updateConnectionStatus: (status) =>
    set((state) => ({
      snapshot: state.snapshot ? {
        ...state.snapshot,
        connectionStatus: status,
        lastHeartbeat: new Date().toISOString(),
        timestamp: new Date().toISOString()
      } : state.snapshot
    })),
  
  updateMcpServers: (servers) =>
    set((state) => ({
      snapshot: state.snapshot ? {
        ...state.snapshot,
        mcpServers: servers,
        activeMcpTools: servers.reduce(
          (sum, s) => sum + (s.tools_count || 0),
          0
        ),
        timestamp: new Date().toISOString()
      } : state.snapshot
    })),
  
  updateActiveTasks: (tasks) =>
    set((state) => ({
      snapshot: state.snapshot ? {
        ...state.snapshot,
        activeTasks: tasks.filter(
          (t) => t.status === 'running' || t.status === 'pending'
        ),
        timestamp: new Date().toISOString()
      } : state.snapshot
    })),
  
  updatePreviewStatus: (status) =>
    set((state) => ({
      snapshot: state.snapshot ? {
        ...state.snapshot,
        previewStatus: status,
        timestamp: new Date().toISOString()
      } : state.snapshot
    })),
  
  updateUsage: (inputTokens, outputTokens, cost) =>
    set((state) => ({
      snapshot: state.snapshot ? {
        ...state.snapshot,
        totalInputTokens: inputTokens,
        totalOutputTokens: outputTokens,
        estimatedCost: cost,
        timestamp: new Date().toISOString()
      } : state.snapshot
    })),
  
  setSnapshot: (snapshot) =>
    set({ 
      snapshot, 
      lastUpdate: new Date().toISOString() 
    }),
  
  startPolling: () =>
    set({ isPolling: true }),
  
  stopPolling: () =>
    set({ isPolling: false }),
  
  reset: () =>
    set({ 
      snapshot: initialSnapshot, 
      lastUpdate: null 
    }),
}))

// Selector hooks for common use cases
export const selectProviderHealth = (state: TelemetryState) => state.snapshot?.providerHealth
export const selectConnectionStatus = (state: TelemetryState) => state.snapshot?.connectionStatus
export const selectMcpServers = (state: TelemetryState) => state.snapshot?.mcpServers
export const selectActiveTasks = (state: TelemetryState) => state.snapshot?.activeTasks
export const selectEstimatedCost = (state: TelemetryState) => state.snapshot?.estimatedCost

// Telemetry polling service
export class TelemetryService {
  private intervalId: number | null = null
  private unlisteners: (() => void)[] = []
  
  async start(): Promise<void> {
    // Subscribe to events
    const unlistenHealth = await listen<ProviderHealth>('provider_health_update', (event) => {
      useTelemetryStore.getState().updateProviderHealth(event.payload)
    })
    this.unlisteners.push(unlistenHealth)
    
    const unlistenMcp = await listen<McpServerStatus[]>('mcp_servers_update', (event) => {
      useTelemetryStore.getState().updateMcpServers(event.payload)
    })
    this.unlisteners.push(unlistenMcp)
    
    const unlistenTasks = await listen<BackgroundTask[]>('background_tasks_update', (event) => {
      useTelemetryStore.getState().updateActiveTasks(event.payload)
    })
    this.unlisteners.push(unlistenTasks)
    
    const unlistenPreview = await listen<{ status: string; target: string | null; url: string | null }>(
      'preview_status_update',
      (event) => {
        useTelemetryStore.getState().updatePreviewStatus(event.payload)
      }
    )
    this.unlisteners.push(unlistenPreview)
    
    // Start polling for provider health
    this.intervalId = window.setInterval(() => {
      this.pollProviderHealth()
      this.pollMcpStatus()
    }, 30000) // Poll every 30 seconds
    
    // Initial poll
    await this.pollProviderHealth()
    await this.pollMcpStatus()
    
    // Mark connection as connected
    useTelemetryStore.getState().updateConnectionStatus('connected')
  }
  
  stop(): void {
    if (this.intervalId !== null) {
      clearInterval(this.intervalId)
      this.intervalId = null
    }
    this.unlisteners.forEach((unlisten) => unlisten())
    this.unlisteners = []
    useTelemetryStore.getState().updateConnectionStatus('disconnected')
  }
  
  private async pollProviderHealth(): Promise<void> {
    try {
      const health = await invoke<ProviderHealth>('get_provider_health')
      useTelemetryStore.getState().updateProviderHealth(health)
    } catch (error) {
      console.warn('Failed to poll provider health:', error)
    }
  }
  
  private async pollMcpStatus(): Promise<void> {
    try {
      const servers = await invoke<McpServerStatus[]>('list_mcp_servers')
      // Transform to status format
      const statuses: McpServerStatus[] = servers.map((s: any) => ({
        id: s.id,
        name: s.name,
        state: s.state,
        tools_count: s.tools?.length || 0,
        error: s.error,
      }))
      useTelemetryStore.getState().updateMcpServers(statuses)
    } catch (error) {
      console.warn('Failed to poll MCP status:', error)
    }
  }
}

// Singleton instance
export const telemetryService = new TelemetryService()
