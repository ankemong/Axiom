import { useState } from 'react'
import { cn } from '../../lib/utils'
import { useEditorStore, type PendingPatch } from '../../stores/editorStore'

interface DiffOverlayProps {
  patches: PendingPatch[]
}

export function DiffOverlay({ patches }: DiffOverlayProps) {
  const [expandedPatch, setExpandedPatch] = useState<string | null>(null)
  const activeFilePath = useEditorStore((s) => s.activeFilePath)
  const { applyPatch, rejectPatch } = useEditorStore()

  if (patches.length === 0 || !activeFilePath) return null

  const activePatch = patches[patches.length - 1]

  const handleReject = () => {
    rejectPatch(activeFilePath, activePatch.id)
  }

  const handleApply = () => {
    applyPatch(activeFilePath, activePatch.id)
  }

  return (
    <div className="absolute top-0 right-0 z-10 m-2 max-w-md">
      <div className="rounded-lg border border-purple-500/30 bg-purple-500/10 p-3 shadow-lg">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <span className="text-purple-400">📝</span>
            <span className="text-sm font-medium text-purple-400">
              Pending Patch ({patches.length})
            </span>
          </div>
          <button
            className="text-xs text-muted-foreground hover:text-foreground"
            onClick={() => setExpandedPatch(expandedPatch ? null : activePatch.id)}
          >
            {expandedPatch ? 'Hide' : 'Show'}
          </button>
        </div>

        {expandedPatch === activePatch.id && (
          <div className="mt-3 space-y-2">
            <div className="text-xs text-muted-foreground">
              Source: {activePatch.source} • {new Date(activePatch.createdAt).toLocaleTimeString()}
            </div>

            {/* Diff preview */}
            <div className="max-h-48 overflow-auto rounded bg-black/20 font-mono text-xs">
              {activePatch.hunks.map((hunk, hunkIdx) => (
                <div key={hunkIdx}>
                  <div className="sticky top-0 bg-muted/50 px-2 py-1 text-muted-foreground">
                    @@ -{hunk.oldStart},{hunk.oldLines} +{hunk.newStart},{hunk.newLines} @@
                  </div>
                  {hunk.changes.slice(0, 10).map((change, changeIdx) => (
                    <div
                      key={changeIdx}
                      className={cn(
                        'flex px-2',
                        change.type === 'added' && 'bg-green-500/20 text-green-300',
                        change.type === 'removed' && 'bg-red-500/20 text-red-300',
                      )}
                    >
                      <span className="w-6 shrink-0 text-right text-muted-foreground/50">
                        {change.oldLine || ''}
                      </span>
                      <span className="w-6 shrink-0 text-right text-muted-foreground/50">
                        {change.newLine || ''}
                      </span>
                      <span className="w-4 text-center">
                        {change.type === 'added' ? '+' : change.type === 'removed' ? '-' : ' '}
                      </span>
                      <span className="flex-1 truncate">{change.content || ' '}</span>
                    </div>
                  ))}
                  {hunk.changes.length > 10 && (
                    <div className="px-2 py-1 text-muted-foreground">
                      ... {hunk.changes.length - 10} more lines
                    </div>
                  )}
                </div>
              ))}
            </div>

            {/* Actions */}
            <div className="flex gap-2">
              <button
                className="flex-1 rounded border border-border bg-background px-3 py-1.5 text-xs font-medium hover:bg-accent"
                onClick={handleReject}
              >
                Reject
              </button>
              <button
                className="flex-1 rounded bg-purple-500 px-3 py-1.5 text-xs font-medium text-white hover:bg-purple-600"
                onClick={handleApply}
              >
                Apply
              </button>
            </div>
          </div>
        )}

        {!expandedPatch && (
          <div className="mt-2 flex gap-2">
            <button
              className="flex-1 rounded border border-border bg-background px-2 py-1 text-xs hover:bg-accent"
              onClick={handleReject}
            >
              Reject
            </button>
            <button
              className="flex-1 rounded bg-purple-500 px-2 py-1 text-xs font-medium text-white hover:bg-purple-600"
              onClick={handleApply}
            >
              Apply
            </button>
          </div>
        )}
      </div>
    </div>
  )
}
