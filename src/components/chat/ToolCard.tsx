import { useState } from 'react'
import { cn } from '../../lib/utils'
import type { ToolCallInfo } from '../../stores/runtimeStore'

interface ToolCardProps {
  toolCall: ToolCallInfo
}

const STATUS_CONFIG = {
  pending: {
    icon: '⏳',
    label: 'Waiting',
    color: 'text-yellow-400',
    bgColor: 'bg-yellow-500/10',
    borderColor: 'border-yellow-500/30',
  },
  running: {
    icon: '⚡',
    label: 'Executing',
    color: 'text-blue-400',
    bgColor: 'bg-blue-500/10',
    borderColor: 'border-blue-500/30',
  },
  completed: {
    icon: '✓',
    label: 'Completed',
    color: 'text-green-400',
    bgColor: 'bg-green-500/10',
    borderColor: 'border-green-500/30',
  },
  failed: {
    icon: '✗',
    label: 'Failed',
    color: 'text-red-400',
    bgColor: 'bg-red-500/10',
    borderColor: 'border-red-500/30',
  },
} as const

/**
 * Check if input is a non-empty object suitable for display.
 */
function isNonEmptyObject(input: unknown): input is Record<string, unknown> {
  return input !== null && input !== undefined && typeof input === 'object' && !Array.isArray(input)
}

/**
 * ToolCard displays real-time tool execution status from the runtime.
 * Shows tool name, input parameters, and output/result.
 */
export function ToolCard({ toolCall }: ToolCardProps) {
  const [expanded, setExpanded] = useState(false)
  const config = STATUS_CONFIG[toolCall.status]

  // Get a readable summary of the tool input
  const inputSummary = getToolInputSummary(toolCall.name, toolCall.input)

  // Check if input should be displayed
  const inputObject = isNonEmptyObject(toolCall.input) ? toolCall.input : null
  const hasInput = inputObject !== null && Object.keys(inputObject).length > 0

  return (
    <div
      className={cn(
        'rounded-lg border overflow-hidden transition-colors',
        config.bgColor,
        config.borderColor,
      )}
    >
      {/* Header - always visible */}
      <button
        className="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-accent/30"
        onClick={() => setExpanded(!expanded)}
      >
        {/* Status icon with animation for running state */}
        <span
          className={cn(
            'text-base',
            config.color,
            toolCall.status === 'running' && 'animate-pulse',
          )}
        >
          {config.icon}
        </span>

        {/* Tool name */}
        <span className="font-mono text-sm font-medium">{toolCall.name}</span>

        {/* Input summary */}
        <span className="flex-1 truncate text-xs text-muted-foreground">{inputSummary}</span>

        {/* Status label */}
        <span className={cn('text-xs font-medium', config.color)}>{config.label}</span>

        {/* Expand toggle */}
        <span className="text-muted-foreground/60 text-xs">{expanded ? '▾' : '▸'}</span>
      </button>

      {/* Expanded content */}
      {expanded && (
        <div className="border-t border-border/50 px-4 py-3 space-y-3">
          {/* Input */}
          {hasInput && inputObject && (
            <div>
              <div className="text-xs font-medium text-muted-foreground mb-1.5">Input</div>
              <pre className="rounded bg-muted/30 p-3 text-xs font-mono overflow-x-auto">
                {JSON.stringify(inputObject, null, 2)}
              </pre>
            </div>
          )}

          {/* Output - shown when completed */}
          {toolCall.status === 'completed' && toolCall.output && (
            <div>
              <div className="text-xs font-medium text-green-400 mb-1.5">Output</div>
              <pre className="rounded bg-green-500/5 p-3 text-xs font-mono overflow-x-auto whitespace-pre-wrap max-h-48">
                {toolCall.output}
              </pre>
            </div>
          )}

          {/* Error - shown when failed */}
          {toolCall.status === 'failed' && toolCall.output && (
            <div>
              <div className="text-xs font-medium text-red-400 mb-1.5">Error</div>
              <pre className="rounded bg-red-500/5 p-3 text-xs font-mono text-red-400 overflow-x-auto max-h-48">
                {toolCall.output}
              </pre>
            </div>
          )}
        </div>
      )}
    </div>
  )
}

/**
 * Generate a readable summary of tool input for the collapsed view.
 */
function getToolInputSummary(toolName: string, input: unknown): string {
  if (!isNonEmptyObject(input)) return ''

  switch (toolName) {
    case 'read_file':
    case 'write_file':
    case 'edit_file':
      return String(input.path ?? input.filename ?? '')
    case 'execute_command':
      return String(input.command ?? '')
    case 'search_files':
      return String(input.pattern ?? input.query ?? '')
    case 'list_directory':
      return String(input.path ?? '')
    default:
      // Try to get a meaningful summary
      if (input.path) return String(input.path)
      if (input.command) return String(input.command)
      if (input.query) return String(input.query)
      if (input.pattern) return String(input.pattern)
      return ''
  }
}
