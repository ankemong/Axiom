import { useState, useEffect, useRef, useCallback } from 'react'
import { onCommandOutput, onCommandComplete, onCommandStarted } from '../../services/ipc/terminal'
import type {
  CommandOutputEvent,
  CommandCompleteEvent,
  CommandStartedEvent,
} from '../../services/ipc/terminal'
import { cn } from '../../lib/utils'

interface TerminalOutputProps {
  isVisible?: boolean
}

interface TerminalEntry {
  sessionId: string
  command?: string
  output: string
  isComplete: boolean
  exitCode?: number
  hasError: boolean
  timestamp: number
}

// Maximum number of terminal entries to keep
const MAX_ENTRIES = 50
// Maximum output length per entry (in characters)
const MAX_OUTPUT_LENGTH = 100000

export function TerminalOutput({ isVisible = false }: TerminalOutputProps) {
  const [expanded, setExpanded] = useState(isVisible)
  const [entries, setEntries] = useState<Map<string, TerminalEntry>>(new Map())
  const outputRef = useRef<HTMLDivElement>(null)

  // Cleanup old entries when exceeding MAX_ENTRIES
  const cleanupOldEntries = useCallback((entries: Map<string, TerminalEntry>) => {
    if (entries.size <= MAX_ENTRIES) return entries
    
    // Sort by timestamp and keep only the most recent entries
    const sortedEntries = Array.from(entries.entries())
      .sort((a, b) => b[1].timestamp - a[1].timestamp)
      .slice(0, MAX_ENTRIES)
    
    return new Map(sortedEntries)
  }, [])

  // Truncate output if too long
  const truncateOutput = useCallback((output: string): string => {
    if (output.length <= MAX_OUTPUT_LENGTH) return output
    return output.slice(-MAX_OUTPUT_LENGTH)
  }, [])

  // Auto-scroll to bottom on new output
  useEffect(() => {
    if (outputRef.current) {
      outputRef.current.scrollTop = outputRef.current.scrollHeight
    }
  }, [entries])

  // Listen for command events
  useEffect(() => {
    let unlistenOutput: (() => void) | undefined
    let unlistenComplete: (() => void) | undefined
    let unlistenStarted: (() => void) | undefined

    const setupListeners = async () => {
      unlistenStarted = await onCommandStarted((data: CommandStartedEvent) => {
        setEntries((prev) => {
          const next = new Map(prev)
          next.set(data.session_id, {
            sessionId: data.session_id,
            command: data.command,
            output: '',
            isComplete: false,
            hasError: false,
            timestamp: Date.now(),
          })
          return cleanupOldEntries(next)
        })
      })

      unlistenOutput = await onCommandOutput((data: CommandOutputEvent) => {
        setEntries((prev) => {
          const next = new Map(prev)
          const existing = next.get(data.session_id) || {
            sessionId: data.session_id,
            output: '',
            isComplete: false,
            hasError: data.stream === 'stderr',
            timestamp: Date.now(),
          }
          const newOutput = truncateOutput(existing.output + data.output)
          next.set(data.session_id, {
            ...existing,
            output: newOutput,
            hasError: existing.hasError || data.stream === 'stderr',
          })
          return next
        })
      })

      unlistenComplete = await onCommandComplete((data: CommandCompleteEvent) => {
        setEntries((prev) => {
          const next = new Map(prev)
          const existing = next.get(data.session_id)
          if (existing) {
            next.set(data.session_id, {
              ...existing,
              isComplete: true,
              exitCode: data.exit_code,
            })
          }
          return cleanupOldEntries(next)
        })
      })
    }

    setupListeners()

    return () => {
      unlistenStarted?.()
      unlistenOutput?.()
      unlistenComplete?.()
    }
  }, [])

  const totalLines = Array.from(entries.values()).reduce(
    (sum, e) => sum + e.output.split('\n').length,
    0,
  )

  const activeCommands = Array.from(entries.values()).filter((e) => !e.isComplete)

  if (!expanded && activeCommands.length === 0) {
    return null
  }

  return (
    <div className="border-t border-border">
      {/* Toggle bar */}
      <button
        className="flex w-full items-center justify-between px-3 py-1.5 text-xs text-muted-foreground hover:bg-accent"
        onClick={() => setExpanded(!expanded)}
      >
        <div className="flex items-center gap-2">
          {activeCommands.length > 0 && (
            <span className="inline-block h-2 w-2 animate-pulse rounded-full bg-green-500" />
          )}
          <span>Terminal</span>
          {totalLines > 0 && <span className="text-muted-foreground/60">({totalLines} lines)</span>}
          {activeCommands.length > 0 && (
            <span className="rounded bg-green-500/20 px-1.5 py-0.5 text-green-400">
              {activeCommands.length} running
            </span>
          )}
        </div>
        <span>{expanded ? '▾' : '▸'}</span>
      </button>

      {/* Output area */}
      {expanded && (
        <div ref={outputRef} className="max-h-64 overflow-y-auto bg-muted/50 p-3 font-mono text-xs">
          {entries.size === 0 ? (
            <span className="text-muted-foreground">No output</span>
          ) : (
            Array.from(entries.values()).map((entry) => (
              <div key={entry.sessionId} className="mb-3 last:mb-0">
                {entry.command && (
                  <div className="mb-1 flex items-center gap-2">
                    <span className="text-muted-foreground">$</span>
                    <span className="text-foreground">{entry.command}</span>
                    {entry.isComplete && (
                      <span
                        className={cn(
                          'ml-auto text-xs',
                          entry.exitCode === 0 ? 'text-green-500' : 'text-red-500',
                        )}
                      >
                        exited with {entry.exitCode}
                      </span>
                    )}
                  </div>
                )}
                <pre
                  className={cn(
                    'whitespace-pre-wrap break-all',
                    entry.hasError ? 'text-red-400' : 'text-foreground',
                  )}
                >
                  {entry.output}
                </pre>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  )
}
