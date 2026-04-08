import { useState } from 'react'
import { cn } from '../../lib/utils'

export type ToolStatusType = 'pending' | 'running' | 'success' | 'error' | 'cancelled'

interface ToolStatusProps {
  toolName: string
  status: ToolStatusType
  input?: Record<string, unknown>
  output?: string
  error?: string
  onConfirm?: () => void
  onReject?: () => void
}

const STATUS_CONFIG: Record<
  ToolStatusType,
  { icon: string; label: string; color: string; bgColor: string }
> = {
  pending: {
    icon: '⏳',
    label: 'Waiting for confirmation',
    color: 'text-yellow-400',
    bgColor: 'bg-yellow-500/10',
  },
  running: { icon: '⚡', label: 'Executing...', color: 'text-blue-400', bgColor: 'bg-blue-500/10' },
  success: { icon: '✓', label: 'Completed', color: 'text-green-400', bgColor: 'bg-green-500/10' },
  error: { icon: '✗', label: 'Failed', color: 'text-red-400', bgColor: 'bg-red-500/10' },
  cancelled: {
    icon: '⊘',
    label: 'Cancelled',
    color: 'text-muted-foreground',
    bgColor: 'bg-muted/30',
  },
}

export function ToolStatus({
  toolName,
  status,
  input,
  output,
  error,
  onConfirm,
  onReject,
}: ToolStatusProps) {
  const [expanded, setExpanded] = useState(false)
  const config = STATUS_CONFIG[status]

  return (
    <div className={cn('my-2 rounded-lg border overflow-hidden', config.bgColor)}>
      {/* Header */}
      <button
        className="flex w-full items-center gap-2 px-3 py-2 text-sm hover:bg-accent/50"
        onClick={() => setExpanded(!expanded)}
      >
        <span className={cn('text-base', config.color)}>{config.icon}</span>
        <span className="font-mono font-medium">{toolName}</span>
        <span className={cn('ml-auto text-xs', config.color)}>{config.label}</span>
        <span className="text-muted-foreground/60 text-xs">{expanded ? '▾' : '▸'}</span>
      </button>

      {/* Expanded content */}
      {expanded && (
        <div className="border-t border-border/50 px-3 py-2 space-y-2">
          {/* Input */}
          {input && (
            <div>
              <div className="text-xs font-medium text-muted-foreground mb-1">Input:</div>
              <pre className="rounded bg-muted/50 p-2 text-xs font-mono overflow-x-auto">
                {JSON.stringify(input, null, 2)}
              </pre>
            </div>
          )}

          {/* Output */}
          {output && status === 'success' && (
            <div>
              <div className="text-xs font-medium text-green-400 mb-1">Output:</div>
              <pre className="rounded bg-green-500/5 p-2 text-xs font-mono overflow-x-auto whitespace-pre-wrap">
                {output}
              </pre>
            </div>
          )}

          {/* Error */}
          {error && status === 'error' && (
            <div>
              <div className="text-xs font-medium text-red-400 mb-1">Error:</div>
              <pre className="rounded bg-red-500/5 p-2 text-xs font-mono text-red-400 overflow-x-auto">
                {error}
              </pre>
            </div>
          )}

          {/* Confirmation buttons */}
          {status === 'pending' && onConfirm && onReject && (
            <div className="flex gap-2 pt-1">
              <button
                className="rounded bg-green-500/20 px-3 py-1.5 text-xs font-medium text-green-400 hover:bg-green-500/30"
                onClick={onConfirm}
              >
                Allow
              </button>
              <button
                className="rounded bg-red-500/20 px-3 py-1.5 text-xs font-medium text-red-400 hover:bg-red-500/30"
                onClick={onReject}
              >
                Deny
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  )
}
