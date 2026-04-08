/**
 * Editor diagnostics service.
 * Provides diagnostics integration with Monaco editor.
 */

export interface Diagnostic {
  id: string
  source: string
  severity: 'error' | 'warning' | 'info' | 'hint'
  message: string
  startLine: number
  startColumn: number
  endLine: number
  endColumn: number
  code?: string
  related?: Array<{
    message: string
    path: string
    line: number
    column: number
  }>
}

export interface CodeAction {
  id: string
  title: string
  kind: 'quickfix' | 'refactor' | 'source'
  edit: {
    path: string
    edits: Array<{
      startLine: number
      startColumn: number
      endLine: number
      endColumn: number
      newText: string
    }>
  }
  isPreferred?: boolean
  diagnostics?: string[]
}

/**
 * Convert diagnostic to Monaco marker data.
 */
export function diagnosticToMarker(diagnostic: Diagnostic): {
  severity: number
  message: string
  startLineNumber: number
  startColumn: number
  endLineNumber: number
  endColumn: number
  source: string
  code?: string
  relatedInformation?: Array<{
    resource: { path: string }
    message: string
    startLineNumber: number
    startColumn: number
    endLineNumber: number
    endColumn: number
  }>
} {
  return {
    severity: severityToMonaco(diagnostic.severity),
    message: diagnostic.message,
    startLineNumber: diagnostic.startLine,
    startColumn: diagnostic.startColumn,
    endLineNumber: diagnostic.endLine,
    endColumn: diagnostic.endColumn,
    source: diagnostic.source,
    code: diagnostic.code,
    relatedInformation: diagnostic.related?.map((r) => ({
      resource: { path: r.path },
      message: r.message,
      startLineNumber: r.line,
      startColumn: r.column,
      endLineNumber: r.line,
      endColumn: r.column + 1,
    })),
  }
}

function severityToMonaco(severity: Diagnostic['severity']): number {
  switch (severity) {
    case 'error':
      return 8 // MarkerSeverity.Error
    case 'warning':
      return 4 // MarkerSeverity.Warning
    case 'info':
      return 2 // MarkerSeverity.Info
    case 'hint':
      return 1 // MarkerSeverity.Hint
  }
}

/**
 * Apply code action to content.
 */
export function applyCodeAction(content: string, action: CodeAction): string {
  const lines = content.split('\n')
  
  // Sort edits by position (reverse order) to avoid offset issues
  const sortedEdits = [...action.edit.edits].sort((a, b) => {
    if (b.startLine !== a.startLine) return b.startLine - a.startLine
    return b.startColumn - a.startColumn
  })

  for (const edit of sortedEdits) {
    // Simple line-based edit (for now)
    if (edit.startLine === edit.endLine) {
      const line = lines[edit.startLine - 1]
      if (line) {
        lines[edit.startLine - 1] =
          line.substring(0, edit.startColumn - 1) +
          edit.newText +
          line.substring(edit.endColumn - 1)
      }
    } else {
      // Multi-line edit: replace entire range
      const beforeLines = lines.slice(0, edit.startLine - 1)
      const afterLines = lines.slice(edit.endLine)
      const beforeText = lines[edit.startLine - 1]?.substring(0, edit.startColumn - 1) || ''
      const afterText = lines[edit.endLine - 1]?.substring(edit.endColumn - 1) || ''
      const newLines = (beforeText + edit.newText + afterText).split('\n')
      lines.length = 0
      lines.push(...beforeLines, ...newLines, ...afterLines)
    }
  }

  return lines.join('\n')
}

/**
 * Compute diff between original and modified content.
 */
export interface DiffHunk {
  oldStart: number
  oldLines: number
  newStart: number
  newLines: number
  changes: Array<{
    type: 'context' | 'added' | 'removed'
    content: string
    oldLine?: number
    newLine?: number
  }>
}

export function computeDiff(original: string, modified: string): DiffHunk[] {
  const originalLines = original.split('\n')
  const modifiedLines = modified.split('\n')
  const hunks: DiffHunk[] = []

  // Simple LCS-based diff
  let oldIdx = 0
  let newIdx = 0
  let currentHunk: DiffHunk | null = null

  while (oldIdx < originalLines.length || newIdx < modifiedLines.length) {
    const oldLine = originalLines[oldIdx]
    const newLine = modifiedLines[newIdx]

    if (oldLine === newLine && oldIdx < originalLines.length && newIdx < modifiedLines.length) {
      // Context line
      if (currentHunk) {
        currentHunk.changes.push({
          type: 'context',
          content: oldLine,
          oldLine: oldIdx + 1,
          newLine: newIdx + 1,
        })
      }
      oldIdx++
      newIdx++
    } else {
      // Start a new hunk if needed
      if (!currentHunk) {
        currentHunk = {
          oldStart: oldIdx + 1,
          oldLines: 0,
          newStart: newIdx + 1,
          newLines: 0,
          changes: [],
        }
        hunks.push(currentHunk)
      }

      if (oldIdx < originalLines.length && (newIdx >= modifiedLines.length || oldLine !== modifiedLines[newIdx])) {
        // Removed line
        currentHunk.changes.push({
          type: 'removed',
          content: oldLine,
          oldLine: oldIdx + 1,
        })
        currentHunk.oldLines++
        oldIdx++
      } else if (newIdx < modifiedLines.length) {
        // Added line
        currentHunk.changes.push({
          type: 'added',
          content: newLine,
          newLine: newIdx + 1,
        })
        currentHunk.newLines++
        newIdx++
      }
    }

    // End hunk after context window
    if (currentHunk) {
      const lastChange = currentHunk.changes[currentHunk.changes.length - 1]
      if (lastChange?.type === 'context') {
        const contextAfter = currentHunk.changes
          .slice(currentHunk.changes.findIndex(c => c.type !== 'context'))
          .filter(c => c.type === 'context').length
        if (contextAfter >= 3) {
          currentHunk = null
        }
      }
    }
  }

  return hunks
}
