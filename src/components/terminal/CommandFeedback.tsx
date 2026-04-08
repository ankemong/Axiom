import { cn } from '../../lib/utils'

interface CommandFeedbackProps {
  command: string
  output: string
  exitCode: number | null
  duration?: number
}

export function CommandFeedback({ command, output, exitCode, duration }: CommandFeedbackProps) {
  const isSuccess = exitCode === 0
  const hasOutput = output.trim().length > 0

  return (
    <div
      className={cn(
        'my-2 rounded-lg border overflow-hidden',
        isSuccess ? 'border-green-500/30' : 'border-red-500/30',
      )}
    >
      {/* Command header */}
      <div
        className={cn(
          'flex items-center gap-2 px-3 py-2 text-sm font-mono',
          isSuccess ? 'bg-green-500/10' : 'bg-red-500/10',
        )}
      >
        <span className={cn('text-base', isSuccess ? 'text-green-400' : 'text-red-400')}>
          {isSuccess ? '✓' : '✗'}
        </span>
        <span className="truncate flex-1">{command}</span>
        <div className="flex items-center gap-2 text-xs text-muted-foreground">
          {duration !== undefined && <span>{duration}ms</span>}
          <span
            className={cn(
              'rounded px-1.5 py-0.5',
              isSuccess ? 'bg-green-500/20 text-green-400' : 'bg-red-500/20 text-red-400',
            )}
          >
            exit {exitCode}
          </span>
        </div>
      </div>

      {/* Output */}
      {hasOutput && (
        <div className="border-t border-border/50">
          <pre className="max-h-48 overflow-auto bg-muted/30 p-3 text-xs font-mono whitespace-pre-wrap">
            {output}
          </pre>
        </div>
      )}
    </div>
  )
}
