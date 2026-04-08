import { useSessionStore } from '../../stores/sessionStore'
import { usePreviewStore } from '../../stores/previewStore'
import { useSettingsStore } from '../../stores/settingsStore'
import { useRuntimeStore, selectUsage, selectDiagnostics, selectPreviewStatus, selectToolCalls } from '../../stores/runtimeStore'
import { useTelemetryStore, selectProviderHealth, selectConnectionStatus, selectMcpServers, selectActiveTasks } from '../../services/telemetry'
import { cn } from '../../lib/utils'

interface StatusBarProps {
  onTogglePreview?: () => void
}

export function StatusBar({ onTogglePreview }: StatusBarProps) {
  const { sessions, activeSessionId } = useSessionStore()
  const { session: previewSession, isPreviewPanelOpen, setPreviewPanelOpen } = usePreviewStore()
  const { modelProvider, defaultModel } = useSettingsStore()
  
  // Runtime store - 直接使用 store 获取数据，不用选择器函数
  const runtimeState = useRuntimeStore()
  const usage = runtimeState.usage
  const diagnostics = runtimeState.diagnostics
  const runtimePreviewStatus = runtimeState.previewStatus
  const activeToolCalls = runtimeState.activeToolCalls
  
  // Telemetry store - 直接使用 store 获取数据
  const telemetryState = useTelemetryStore()
  const providerHealth = telemetryState.snapshot?.providerHealth
  const connectionStatus = telemetryState.snapshot?.connectionStatus || 'disconnected'
  const mcpServers = telemetryState.snapshot?.mcpServers
  const activeTasks = telemetryState.snapshot?.activeTasks

  // Derive active session name
  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const sessionName =
    activeSession?.name || activeSession?.workspace_path?.split(/[/\\]/).pop() || '未连接'

  // Preview status - use runtime preview status as primary
  const previewState = runtimePreviewStatus?.status ?? previewSession?.status.state ?? 'idle'
  const previewStatusText =
    previewState === 'running'
      ? '预览就绪'
      : previewState === 'starting'
        ? '预览启动中'
        : previewState === 'error'
          ? '预览错误'
          : previewState === 'stopped'
            ? '预览已停止'
            : '预览未启动'

  const previewDotColor =
    previewState === 'running'
      ? 'bg-green-500'
      : previewState === 'error'
        ? 'bg-red-500'
        : previewState === 'starting'
          ? 'bg-yellow-500 animate-pulse'
          : 'bg-gray-500'

  const handleTogglePreview = () => {
    if (onTogglePreview) {
      onTogglePreview()
    } else {
      setPreviewPanelOpen(!isPreviewPanelOpen)
    }
  }

  const modelDisplay = defaultModel || modelProvider || '未选择模型'

  // Format usage for display
  const usageDisplay = usage
    ? `${usage.input_tokens + usage.output_tokens} tokens`
    : null
  
  // Format cost estimate
  const costDisplay = usage?.cost_estimate
    ? `$${usage.cost_estimate.toFixed(4)}`
    : null

  // Get critical diagnostics
  const criticalDiagnostics = diagnostics.filter((d) => d.severity === 'error')
  
  // Count running tools
  const runningToolsCount = Array.from(activeToolCalls.values()).filter(
    (t) => t.status === 'running'
  ).length
  
  // MCP servers status
  const mcpServersList = mcpServers || []
  const runningMcpCount = mcpServersList.filter((s) => s.state === 'running').length
  const totalMcpTools = mcpServersList.reduce((sum, s) => sum + (s.tools_count || 0), 0)
  
  // Active background tasks
  const activeTasksList = activeTasks || []
  const runningTasksCount = activeTasksList.filter((t) => t.status === 'running').length
  
  // Provider health indicator
  const providerDotColor = providerHealth?.is_healthy
    ? 'bg-green-500'
    : providerHealth?.is_healthy === false
      ? 'bg-red-500'
      : 'bg-gray-500'
  
  // Connection status
  const connectionDotColor =
    connectionStatus === 'connected'
      ? 'bg-green-500'
      : connectionStatus === 'connecting'
        ? 'bg-yellow-500 animate-pulse'
        : 'bg-red-500'

  return (
    <div className="flex h-6 items-center justify-between border-t border-border bg-statusbar text-statusbar-foreground px-3 text-xs select-none">
      {/* Left: Session name + Diagnostics */}
      <div className="flex items-center gap-3">
        <span className="text-muted-foreground">会话:</span>
        <span className="truncate max-w-[180px] font-medium">{sessionName}</span>
        {criticalDiagnostics.length > 0 && (
          <span 
            className="text-red-400 ml-2 cursor-help" 
            title={criticalDiagnostics.map((d) => `${d.category}: ${d.message}`).join('\n')}
          >
            ⚠ {criticalDiagnostics.length}
          </span>
        )}
        {runningToolsCount > 0 && (
          <span className="text-blue-400 ml-2" title={`${runningToolsCount} 个工具正在执行`}>
            ⚙ {runningToolsCount}
          </span>
        )}
        {runningTasksCount > 0 && (
          <span className="text-purple-400 ml-2" title={`${runningTasksCount} 个后台任务运行中`}>
            ◷ {runningTasksCount}
          </span>
        )}
      </div>

      {/* Center: Model info + Usage + Provider + MCP */}
      <div className="flex items-center gap-3">
        {/* Provider health */}
        <div className="flex items-center gap-1" title={providerHealth?.provider || 'Provider'}>
          <span className={cn('h-2 w-2 rounded-full', providerDotColor)} />
          <span className="text-muted-foreground">{providerHealth?.provider || 'Provider'}</span>
        </div>
        
        <span className="text-muted-foreground">·</span>
        
        {/* Model */}
        <span className="text-muted-foreground">模型:</span>
        <span className="font-mono">{modelDisplay}</span>
        
        {/* Usage */}
        {usageDisplay && (
          <>
            <span className="text-muted-foreground">·</span>
            <span className="text-muted-foreground">{usageDisplay}</span>
          </>
        )}
        
        {/* Cost */}
        {costDisplay && (
          <>
            <span className="text-muted-foreground">·</span>
            <span className="text-amber-500">{costDisplay}</span>
          </>
        )}
        
        {/* MCP status */}
        {mcpServersList.length > 0 && (
          <>
            <span className="text-muted-foreground">·</span>
            <span 
              className="text-cyan-400 cursor-help" 
              title={`${runningMcpCount}/${mcpServersList.length} MCP 服务器运行中, ${totalMcpTools} 个工具可用`}
            >
              MCP: {runningMcpCount}/{mcpServersList.length}
            </span>
          </>
        )}
      </div>

      {/* Right: Preview + Connection + Toggle */}
      <div className="flex items-center gap-4">
        {/* Preview status */}
        <div className="flex items-center gap-1.5 cursor-help" title={runtimePreviewStatus?.url || previewStatusText}>
          <span className={cn('h-2 w-2 rounded-full', previewDotColor)} />
          <span className="text-muted-foreground">{previewStatusText}</span>
        </div>

        {/* Connection indicator */}
        <div className="flex items-center gap-1.5" title={`连接状态: ${connectionStatus}`}>
          <span className={cn('h-2 w-2 rounded-full', connectionDotColor)} />
          <span>{connectionStatus === 'connected' ? '已连接' : connectionStatus === 'connecting' ? '连接中' : '未连接'}</span>
        </div>

        {/* Preview toggle */}
        <button
          className={cn(
            'rounded px-2 py-0.5 text-xs transition-colors',
            isPreviewPanelOpen
              ? 'bg-primary/20 text-primary hover:bg-primary/30'
              : 'text-muted-foreground hover:bg-accent hover:text-foreground',
          )}
          onClick={handleTogglePreview}
          aria-label="切换预览面板"
        >
          {isPreviewPanelOpen ? '隐藏预览' : '显示预览'}
        </button>
      </div>
    </div>
  )
}
