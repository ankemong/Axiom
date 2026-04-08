import { useState, useCallback } from 'react'
import { cn } from '../../lib/utils'
import { useRuntimeStore, type PatchInfo } from '../../stores/runtimeStore'
import { useSessionStore } from '../../stores/sessionStore'
import { useEditorStore, detectLanguage } from '../../stores/editorStore'
import { usePreviewStore } from '../../stores/previewStore'
import { writeFile } from '../../services/ipc/file'
import { restartPreview } from '../../services/ipc/mobile_preview'

interface PatchCardProps {
  patch: PatchInfo
}

const STATUS_CONFIG = {
  proposed: {
    icon: '📝',
    label: 'Proposed',
    color: 'text-yellow-400',
    bgColor: 'bg-yellow-500/10',
    borderColor: 'border-yellow-500/30',
  },
  applied: {
    icon: '✓',
    label: 'Applied',
    color: 'text-green-400',
    bgColor: 'bg-green-500/10',
    borderColor: 'border-green-500/30',
  },
  rejected: {
    icon: '✗',
    label: 'Rejected',
    color: 'text-red-400',
    bgColor: 'bg-red-500/10',
    borderColor: 'border-red-500/30',
  },
} as const

interface DiffLine {
  type: 'context' | 'added' | 'removed'
  content: string
  oldLine?: number
  newLine?: number
}

/**
 * PatchCard displays patch proposals from the runtime with apply/reject actions.
 * Integrates with the editor to open files after applying.
 */
export function PatchCard({ patch }: PatchCardProps) {
  const [expanded, setExpanded] = useState(true)
  const [isApplying, setIsApplying] = useState(false)

  const { sessions, activeSessionId } = useSessionStore()
  const { openFile } = useEditorStore()
  const { session: previewSession } = usePreviewStore()
  const updatePatchStatus = useRuntimeStore((s) => s.updatePatchStatus)

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  const config = STATUS_CONFIG[patch.status]
  const diffLines = parseDiff(patch.diff)
  const additions = diffLines.filter((l) => l.type === 'added').length
  const deletions = diffLines.filter((l) => l.type === 'removed').length

  const handleApply = useCallback(async () => {
    if (!workspacePath || isApplying) return

    setIsApplying(true)
    try {
      // Extract new content from diff
      const newContent = extractNewContent(patch.diff)

      await writeFile(patch.filePath, workspacePath, newContent)

      // Update patch status in runtime store
      updatePatchStatus(patch.patchId, 'applied')

      // Open the file in editor
      openFile({
        path: patch.filePath,
        name: patch.filePath.split(/[/\\]/).pop() || patch.filePath,
        content: newContent,
        originalContent: newContent,
        language: detectLanguage(patch.filePath),
        isDirty: false,
        isLoading: false,
      })

      // Auto-refresh preview if running
      if (previewSession?.id) {
        try {
          await restartPreview(previewSession.id)
        } catch {
          // Non-critical
        }
      }
    } catch (e) {
      console.error('Failed to apply patch:', e)
      updatePatchStatus(patch.patchId, 'rejected', e instanceof Error ? e.message : 'Failed to apply')
    } finally {
      setIsApplying(false)
    }
  }, [workspacePath, patch, isApplying, openFile, previewSession, updatePatchStatus])

  const handleReject = useCallback(() => {
    updatePatchStatus(patch.patchId, 'rejected')
  }, [patch.patchId, updatePatchStatus])

  return (
    <div
      className={cn(
        'rounded-lg border overflow-hidden transition-colors',
        config.bgColor,
        config.borderColor,
      )}
    >
      {/* Header */}
      <button
        className="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-accent/30"
        onClick={() => setExpanded(!expanded)}
      >
        <span className={cn('text-base', config.color)}>{config.icon}</span>
        <span className="text-sm font-medium">📄 {patch.filePath}</span>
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
        <span className={cn('ml-auto text-xs font-medium', config.color)}>{config.label}</span>
        <span className="text-muted-foreground/60 text-xs">{expanded ? '▾' : '▸'}</span>
      </button>

      {/* Diff content */}
      {expanded && (
        <div className="border-t border-border/50">
          <div className="max-h-64 overflow-auto bg-muted/10 font-mono text-xs">
            {diffLines.map((line, i) => (
              <div
                key={i}
                className={cn(
                  'flex border-b border-border/20',
                  line.type === 'added' && 'bg-green-500/10',
                  line.type === 'removed' && 'bg-red-500/10',
                )}
              >
                <span className="w-10 shrink-0 select-none border-r border-border/20 px-2 py-0.5 text-right text-muted-foreground/40">
                  {line.oldLine ?? line.newLine ?? ''}
                </span>
                <span
                  className={cn(
                    'w-5 shrink-0 select-none text-center',
                    line.type === 'added' && 'text-green-400',
                    line.type === 'removed' && 'text-red-400',
                  )}
                >
                  {line.type === 'added' ? '+' : line.type === 'removed' ? '-' : ' '}
                </span>
                <span className="flex-1 px-2 py-0.5 whitespace-pre">{line.content || ' '}</span>
              </div>
            ))}
          </div>

          {/* Actions - only for proposed patches */}
          {patch.status === 'proposed' && (
            <div className="flex items-center justify-between border-t border-border/50 px-4 py-3">
              <span className="text-xs text-muted-foreground">
                {additions} additions, {deletions} deletions
              </span>
              <div className="flex gap-2">
                <button
                  className="rounded border border-border bg-background px-4 py-1.5 text-sm font-medium hover:bg-accent disabled:opacity-50"
                  onClick={handleReject}
                  disabled={isApplying}
                >
                  Reject
                </button>
                <button
                  className="rounded bg-primary px-4 py-1.5 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50"
                  onClick={handleApply}
                  disabled={isApplying}
                >
                  {isApplying ? 'Applying...' : 'Apply'}
                </button>
              </div>
            </div>
          )}

          {/* Status message for applied/rejected */}
          {patch.status !== 'proposed' && (
            <div className="border-t border-border/50 px-4 py-2 text-xs text-muted-foreground">
              {patch.status === 'applied' && '✓ Changes applied successfully'}
              {patch.status === 'rejected' && (patch.error || '✗ Changes rejected')}
            </div>
          )}
        </div>
      )}
    </div>
  )
}

/**
 * Parse unified diff format into line data.
 */
function parseDiff(diff: string): DiffLine[] {
  const lines = diff.split('\n')
  const result: DiffLine[] = []
  let oldLineNum = 0
  let newLineNum = 0

  for (const line of lines) {
    // Skip diff headers
    if (line.startsWith('---') || line.startsWith('+++') || line.startsWith('@@')) {
      // Parse hunk header to get line numbers
      const match = line.match(/@@ -(\d+),?\d* \+(\d+),?\d* @@/)
      if (match) {
        oldLineNum = parseInt(match[1], 10)
        newLineNum = parseInt(match[2], 10)
      }
      continue
    }

    if (line.startsWith('-')) {
      result.push({ type: 'removed', content: line.slice(1), oldLine: oldLineNum })
      oldLineNum++
    } else if (line.startsWith('+')) {
      result.push({ type: 'added', content: line.slice(1), newLine: newLineNum })
      newLineNum++
    } else if (line.startsWith(' ')) {
      result.push({ type: 'context', content: line.slice(1), oldLine: oldLineNum, newLine: newLineNum })
      oldLineNum++
      newLineNum++
    } else if (line.startsWith('\\')) {
      // "No newline at end of file" marker, skip
      continue
    }
  }

  return result
}

/**
 * Extract the new content from a unified diff.
 */
function extractNewContent(diff: string): string {
  const lines = diff.split('\n')
  const result: string[] = []

  for (const line of lines) {
    // Skip diff headers and hunk markers
    if (
      line.startsWith('---') ||
      line.startsWith('+++') ||
      line.startsWith('@@') ||
      line.startsWith('\\')
    ) {
      continue
    }

    if (line.startsWith('-')) {
      // Skip removed lines
      continue
    } else if (line.startsWith('+')) {
      result.push(line.slice(1))
    } else if (line.startsWith(' ')) {
      result.push(line.slice(1))
    } else if (line === '') {
      result.push('')
    }
  }

  return result.join('\n')
}
