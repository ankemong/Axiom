import type { PreviewState } from '../../services/ipc/mobile_preview'
import { cn } from '../../lib/utils'

interface PreviewStatusBarProps {
  status: PreviewState
}

export function PreviewStatusBar({ status }: PreviewStatusBarProps) {
  const stateColors: Record<string, string> = {
    idle: 'bg-muted-foreground',
    starting: 'bg-blue-500 animate-pulse',
    building: 'bg-yellow-500 animate-pulse',
    ready: 'bg-green-500',
    error: 'bg-red-500',
  }

  const stateLabels: Record<string, string> = {
    idle: 'Idle',
    starting: 'Starting...',
    building: 'Building...',
    ready: 'Ready',
    error: 'Error',
  }

  return (
    <div className="flex w-full items-center gap-2 rounded-md border border-border bg-card px-3 py-1.5">
      <div
        className={cn('h-2 w-2 rounded-full', stateColors[status.state] || 'bg-muted-foreground')}
      />
      <span className="text-xs text-muted-foreground">
        {stateLabels[status.state] || status.state}
      </span>
      {status.state === 'ready' && status.port && (
        <span className="ml-auto text-xs text-muted-foreground">:{status.port}</span>
      )}
      {status.state === 'building' && status.progress != null && (
        <span className="ml-auto text-xs text-muted-foreground">{status.progress}%</span>
      )}
      {status.state === 'error' && status.recoverable && (
        <span className="ml-auto text-xs text-yellow-500">Recoverable</span>
      )}
    </div>
  )
}
