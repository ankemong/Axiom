import { useState } from 'react'
import { cn } from '../../lib/utils'

interface PatchPreviewProps {
  filename: string
  oldContent: string
  newContent: string
  onApply: () => void
  onReject: () => void
  isApplying?: boolean
}

interface DiffLine {
  type: 'context' | 'added' | 'removed'
  content: string
  oldLine?: number
  newLine?: number
}

export function PatchPreview({
  filename,
  oldContent,
  newContent,
  onApply,
  onReject,
  isApplying = false,
}: PatchPreviewProps) {
  const [expanded, setExpanded] = useState(true)

  const diffLines = computeDiff(oldContent, newContent)
  const additions = diffLines.filter((l) => l.type === 'added').length
  const deletions = diffLines.filter((l) => l.type === 'removed').length

  return (
    <div className="my-2 rounded-lg border border-border overflow-hidden bg-card">
      {/* Header */}
      <button
        className="flex w-full items-center gap-3 px-4 py-3 hover:bg-accent/50"
        onClick={() => setExpanded(!expanded)}
      >
        <span className="text-sm font-medium">📄 {filename}</span>
        <div className="flex gap-2 text-xs">
          {additions > 0 && (
            <span className="rounded bg-green-500/20 px-1.5 py-0.5 text-green-400">
              +{additions}
            </span>
          )}
          {deletions > 0 && (
            <span className="rounded bg-red-500/20 px-1.5 py-0.5 text-red-400">-{deletions}</span>
          )}
        </div>
        <span className="ml-auto text-xs text-muted-foreground">
          {expanded ? 'Hide' : 'Show'} diff
        </span>
      </button>

      {/* Diff content */}
      {expanded && (
        <div className="border-t border-border">
          <div className="max-h-64 overflow-auto bg-muted/20 font-mono text-xs">
            {diffLines.map((line, i) => (
              <div
                key={i}
                className={cn(
                  'flex border-b border-border/30',
                  line.type === 'added' && 'bg-green-500/10',
                  line.type === 'removed' && 'bg-red-500/10',
                )}
              >
                <span className="w-10 shrink-0 select-none border-r border-border/30 px-2 py-0.5 text-right text-muted-foreground/50">
                  {line.oldLine ?? line.newLine ?? ''}
                </span>
                <span className="w-4 shrink-0 select-none px-1 text-muted-foreground/60">
                  {line.type === 'added' ? '+' : line.type === 'removed' ? '-' : ' '}
                </span>
                <span className="flex-1 px-2 py-0.5 whitespace-pre">{line.content || ' '}</span>
              </div>
            ))}
          </div>

          {/* Actions */}
          <div className="flex items-center justify-between border-t border-border px-4 py-3">
            <span className="text-xs text-muted-foreground">
              {additions} additions, {deletions} deletions
            </span>
            <div className="flex gap-2">
              <button
                className="rounded border border-border bg-background px-4 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50"
                onClick={onReject}
                disabled={isApplying}
              >
                Reject
              </button>
              <button
                className="rounded bg-primary px-4 py-1.5 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50"
                onClick={onApply}
                disabled={isApplying}
              >
                {isApplying ? 'Applying...' : 'Apply Changes'}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}

function computeDiff(oldContent: string, newContent: string): DiffLine[] {
  const oldLines = oldContent.split('\n')
  const newLines = newContent.split('\n')
  const result: DiffLine[] = []

  const maxLen = Math.max(oldLines.length, newLines.length)
  let oldIdx = 0
  let newIdx = 0

  for (let i = 0; i < maxLen; i++) {
    const oldLine = oldLines[oldIdx]
    const newLine = newLines[newIdx]

    if (oldLine === newLine) {
      result.push({
        type: 'context',
        content: oldLine ?? '',
        oldLine: oldIdx + 1,
        newLine: newIdx + 1,
      })
      oldIdx++
      newIdx++
    } else {
      if (oldLine !== undefined) {
        result.push({ type: 'removed', content: oldLine, oldLine: oldIdx + 1 })
        oldIdx++
      }
      if (newLine !== undefined) {
        result.push({ type: 'added', content: newLine, newLine: newIdx + 1 })
        newIdx++
      }
    }
  }

  return result
}
