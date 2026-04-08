import { cn } from '../../lib/utils'
import type { Diagnostic } from '../../services/diagnostics'

interface DiagnosticsPanelProps {
  diagnostics: Diagnostic[]
  onClose: () => void
}

export function DiagnosticsPanel({ diagnostics, onClose }: DiagnosticsPanelProps) {
  const errors = diagnostics.filter((d) => d.severity === 'error')
  const warnings = diagnostics.filter((d) => d.severity === 'warning')
  const infos = diagnostics.filter((d) => d.severity === 'info' || d.severity === 'hint')

  return (
    <div className="border-t border-border bg-card max-h-48 overflow-auto">
      {/* Header */}
      <div className="sticky top-0 flex items-center justify-between border-b border-border bg-card px-3 py-2">
        <div className="flex items-center gap-3 text-xs">
          {errors.length > 0 && (
            <span className="flex items-center gap-1 text-red-400">
              <span className="h-2 w-2 rounded-full bg-red-400" />
              {errors.length} errors
            </span>
          )}
          {warnings.length > 0 && (
            <span className="flex items-center gap-1 text-yellow-400">
              <span className="h-2 w-2 rounded-full bg-yellow-400" />
              {warnings.length} warnings
            </span>
          )}
          {infos.length > 0 && (
            <span className="flex items-center gap-1 text-blue-400">
              <span className="h-2 w-2 rounded-full bg-blue-400" />
              {infos.length} info
            </span>
          )}
        </div>
        <button
          className="rounded px-2 py-0.5 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
          onClick={onClose}
        >
          Close
        </button>
      </div>

      {/* Diagnostic list */}
      <div className="divide-y divide-border/50">
        {[...errors, ...warnings, ...infos].map((diagnostic) => (
          <DiagnosticItem key={diagnostic.id} diagnostic={diagnostic} />
        ))}
      </div>
    </div>
  )
}

function DiagnosticItem({ diagnostic }: { diagnostic: Diagnostic }) {
  const severityColors = {
    error: 'border-l-red-500 bg-red-500/5',
    warning: 'border-l-yellow-500 bg-yellow-500/5',
    info: 'border-l-blue-500 bg-blue-500/5',
    hint: 'border-l-blue-400 bg-blue-400/5',
  }

  const severityTextColors = {
    error: 'text-red-400',
    warning: 'text-yellow-400',
    info: 'text-blue-400',
    hint: 'text-blue-300',
  }

  return (
    <div
      className={cn(
        'border-l-2 px-3 py-2 hover:bg-accent/30 cursor-pointer',
        severityColors[diagnostic.severity],
      )}
    >
      <div className="flex items-start gap-2">
        <span className={cn('text-xs font-medium', severityTextColors[diagnostic.severity])}>
          {diagnostic.severity.toUpperCase()}
        </span>
        <div className="flex-1 min-w-0">
          <p className="text-sm truncate">{diagnostic.message}</p>
          <div className="flex items-center gap-2 mt-1 text-xs text-muted-foreground">
            <span>
              Line {diagnostic.startLine}, Col {diagnostic.startColumn}
            </span>
            {diagnostic.source && (
              <>
                <span>•</span>
                <span>{diagnostic.source}</span>
              </>
            )}
            {diagnostic.code && (
              <>
                <span>•</span>
                <span>{diagnostic.code}</span>
              </>
            )}
          </div>
        </div>
      </div>

      {/* Related information */}
      {diagnostic.related && diagnostic.related.length > 0 && (
        <div className="mt-2 ml-6 space-y-1">
          {diagnostic.related.map((related, idx) => (
            <div key={idx} className="text-xs text-muted-foreground">
              <span className="font-mono">{related.path}:{related.line}</span>
              <span className="ml-2">{related.message}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  )
}
