import { useRef, useEffect } from 'react'
import { usePreviewStore } from '../../stores/previewStore'
import type { PreviewLog } from '../../services/ipc/mobile_preview'
import { cn } from '../../lib/utils'

interface PreviewLogPanelProps {
  logs: PreviewLog[]
  isVisible: boolean
}

export function PreviewLogPanel({ logs, isVisible }: PreviewLogPanelProps) {
  const { toggleLogVisible } = usePreviewStore()
  const logEndRef = useRef<HTMLDivElement>(null)

  // Auto-scroll to bottom when new logs arrive
  useEffect(() => {
    if (isVisible && logEndRef.current && typeof logEndRef.current.scrollIntoView === 'function') {
      logEndRef.current.scrollIntoView({ behavior: 'smooth' })
    }
  }, [logs, isVisible])

  return (
    <div className="rounded-lg border border-border bg-card overflow-hidden">
      <button
        className="flex w-full items-center justify-between px-3 py-2 text-sm font-medium transition-colors hover:bg-accent"
        onClick={toggleLogVisible}
      >
        <span>
          Runtime Logs <span className="ml-1 text-xs text-muted-foreground">({logs.length})</span>
        </span>
        <span className={cn('text-xs transition-transform', isVisible && 'rotate-180')}>▼</span>
      </button>

      {isVisible && (
        <div className="border-t border-border">
          <div className="h-48 overflow-y-auto bg-muted/30 p-2 font-mono text-xs">
            {logs.length === 0 ? (
              <div className="flex h-full items-center justify-center text-muted-foreground">
                No logs yet
              </div>
            ) : (
              logs.map((log, index) => (
                <div
                  key={index}
                  className={cn(
                    'whitespace-pre-wrap break-words py-0.5',
                    log.stream === 'stderr' ? 'text-red-400' : 'text-muted-foreground',
                  )}
                >
                  <span className="text-muted-foreground/50 select-none">
                    {new Date(log.timestamp).toLocaleTimeString()}
                  </span>{' '}
                  <span
                    className={cn(
                      'select-none',
                      log.stream === 'stderr' ? 'text-red-500/50' : 'text-blue-500/50',
                    )}
                  >
                    [{log.stream === 'stdout' ? 'out' : 'err'}]
                  </span>{' '}
                  {log.content}
                </div>
              ))
            )}
            <div ref={logEndRef} />
          </div>
        </div>
      )}
    </div>
  )
}
