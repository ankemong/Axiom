/**
 * Contextual reference parsing and resolution system.
 *
 * Supports structured input references:
 * - @file.ts              → file reference
 * - @src/utils            → directory reference
 * - @file.ts:10-20        → line range reference
 * - @file.ts:10           → single line reference
 * - @function:myFunc      → function symbol reference
 * - @class:MyClass        → class symbol reference
 * - @symbol:*name*        → symbol search reference
 * - @tab                  → current open tab
 * - @tab:1                → specific tab by index
 */

import { listFiles, readFile } from '../services/ipc/file'
import type { FileInfo } from '../types'

// Re-export for backward compatibility
export interface ResolvedReference {
  type: 'file' | 'directory' | 'lineRange' | 'symbol' | 'tab'
  path: string
  name: string
  content?: string
  startLine?: number
  endLine?: number
  symbolKind?: string
  symbolId?: string
  error?: string
}

export interface ReferenceMatch {
  type: 'file' | 'directory' | 'symbol'
  path: string
  name: string
  displayPath: string
  symbolKind?: string
}

/**
 * Parsed reference from user input.
 */
interface ParsedReference {
  kind: 'file' | 'directory' | 'lineRange' | 'symbol' | 'tab'
  path?: string
  startLine?: number
  endLine?: number
  symbolType?: string
  symbolName?: string
  tabIndex?: number
  raw: string
}

/**
 * Parse a reference string into its components.
 */
export function parseReference(ref: string): ParsedReference {
  const raw = ref.trim()
  let clean = raw.replace(/^@/, '').trim()

  if (!clean) {
    return { kind: 'file', raw }
  }

  // Check for tab reference
  if (clean === 'tab' || clean.startsWith('tab:')) {
    const tabIndexStr = clean.replace(/^tab:?/, '')
    const tabIndex = tabIndexStr ? parseInt(tabIndexStr, 10) : undefined
    return { kind: 'tab', tabIndex, raw }
  }

  // Check for symbol reference
  if (clean.startsWith('function:') || clean.startsWith('class:') ||
      clean.startsWith('interface:') || clean.startsWith('symbol:')) {
    const [symbolType, ...nameParts] = clean.split(':')
    const symbolName = nameParts.join(':').trim()
    return { kind: 'symbol', symbolType, symbolName, raw }
  }

  // Check for line range
  const lineRangeMatch = clean.match(/^(.+?):(\d+)(?:-(\d+))?$/)
  if (lineRangeMatch) {
    const [, path, startStr, endStr] = lineRangeMatch
    const startLine = parseInt(startStr, 10)
    const endLine = endStr ? parseInt(endStr, 10) : startLine
    return { kind: 'lineRange', path, startLine, endLine, raw }
  }

  // Default to file/directory reference
  return { kind: 'file', path: clean, raw }
}

/**
 * Resolve a @reference string against the workspace file tree.
 */
export async function resolveReference(
  query: string,
  workspacePath: string,
): Promise<ResolvedReference | null> {
  if (!workspacePath || !query.trim()) return null

  const parsed = parseReference(query)

  switch (parsed.kind) {
    case 'tab':
      // Tab references are handled by the editor store
      return {
        type: 'tab',
        path: '',
        name: parsed.tabIndex !== undefined ? `Tab ${parsed.tabIndex}` : 'Current Tab',
      }

    case 'symbol':
      // Symbol references require symbol service integration
      return {
        type: 'symbol',
        path: '',
        name: parsed.symbolName || '',
        symbolKind: parsed.symbolType,
        symbolId: `${parsed.symbolType}:${parsed.symbolName}`,
      }

    case 'lineRange':
      return resolveLineRangeReference(parsed, workspacePath)

    case 'file':
    case 'directory':
    default:
      return resolveFileReference(parsed, workspacePath)
  }
}

/**
 * Resolve a file or directory reference.
 */
async function resolveFileReference(
  parsed: ParsedReference,
  workspacePath: string,
): Promise<ResolvedReference | null> {
  const query = parsed.path || ''
  if (!query) return null

  try {
    const entries = await listFiles('.', workspacePath)
    const match = findMatch(entries, query, workspacePath)
    if (match) {
      if (match.type === 'file') {
        try {
          const content = await readFile(match.path, workspacePath)
          return {
            type: 'file',
            path: match.path,
            name: match.name,
            content: content.content,
          }
        } catch {
          return {
            type: 'file',
            path: match.path,
            name: match.name,
            error: 'Failed to read file content',
          }
        }
      }
      return {
        type: 'directory',
        path: match.path,
        name: match.name,
      }
    }
  } catch {
    // Workspace not accessible
  }

  return null
}

/**
 * Resolve a line range reference.
 */
async function resolveLineRangeReference(
  parsed: ParsedReference,
  workspacePath: string,
): Promise<ResolvedReference | null> {
  if (!parsed.path) return null

  try {
    const entries = await listFiles('.', workspacePath)
    const match = findMatch(entries, parsed.path, workspacePath)

    if (match && match.type === 'file') {
      const content = await readFile(match.path, workspacePath)
      const lines = content.content.split('\n')
      const startLine = Math.max(1, parsed.startLine || 1)
      const endLine = Math.min(lines.length, parsed.endLine || lines.length)

      const selectedLines = lines.slice(startLine - 1, endLine).join('\n')

      return {
        type: 'lineRange',
        path: match.path,
        name: `${match.name}:${startLine}-${endLine}`,
        content: selectedLines,
        startLine,
        endLine,
      }
    }
  } catch {
    // File not accessible
  }

  return null
}

/**
 * Find matches for a partial @ query (autocomplete).
 */
export async function findReferenceSuggestions(
  query: string,
  workspacePath: string,
): Promise<ReferenceMatch[]> {
  if (!workspacePath) return []

  const parsed = parseReference(query)
  const cleanQuery = (parsed.path || '').toLowerCase()
  if (!cleanQuery) return []

  const results: ReferenceMatch[] = []

  try {
    await collectSuggestions('.', workspacePath, cleanQuery, results, 0, 10)
  } catch {
    // Workspace not accessible
  }

  return results
}

async function collectSuggestions(
  dirPath: string,
  workspacePath: string,
  query: string,
  results: ReferenceMatch[],
  depth: number,
  maxResults: number,
): Promise<void> {
  if (results.length >= maxResults || depth > 5) return

  try {
    const entries = await listFiles(dirPath, workspacePath)

    for (const entry of entries) {
      if (results.length >= maxResults) break

      const name = entry.name.toLowerCase()
      const isHidden = entry.name.startsWith('.')
      if (isHidden) continue

      const displayPath = entry.path.split(/[/\\]/).slice(-3).join('/')

      if (name.includes(query)) {
        results.push({
          type: entry.is_directory ? 'directory' : 'file',
          path: entry.path,
          name: entry.name,
          displayPath,
        })
      }

      if (entry.is_directory && results.length < maxResults) {
        await collectSuggestions(entry.path, workspacePath, query, results, depth + 1, maxResults)
      }
    }
  } catch {
    // Directory not accessible
  }
}

function findMatch(
  entries: FileInfo[],
  query: string,
  _workspacePath: string,
): ReferenceMatch | null {
  const parts = query.split(/[/\\]/)
  const fileName = parts[parts.length - 1]?.toLowerCase() || ''

  // Exact match first
  for (const entry of entries) {
    if (entry.name.toLowerCase() === fileName) {
      return {
        type: entry.is_directory ? 'directory' : 'file',
        path: entry.path,
        name: entry.name,
        displayPath: entry.path.split(/[/\\]/).slice(-3).join('/'),
      }
    }
  }

  // Partial match
  for (const entry of entries) {
    if (entry.name.toLowerCase().includes(fileName)) {
      return {
        type: entry.is_directory ? 'directory' : 'file',
        path: entry.path,
        name: entry.name,
        displayPath: entry.path.split(/[/\\]/).slice(-3).join('/'),
      }
    }
  }

  return null
}

/**
 * Format resolved references into a context string for the AI.
 */
export function formatReferencesForAI(references: ResolvedReference[]): string {
  if (references.length === 0) return ''

  let context = '\n\n--- Referenced Context ---\n'
  for (const ref of references) {
    switch (ref.type) {
      case 'file':
        if (ref.content) {
          context += `\n### File: ${ref.name}\n\`\`\`\n${ref.content}\n\`\`\`\n`
        } else if (ref.error) {
          context += `\n### File: ${ref.name}\n⚠️ ${ref.error}\n`
        }
        break

      case 'lineRange':
        if (ref.content) {
          context += `\n### ${ref.name}\n\`\`\`\n${ref.content}\n\`\`\`\n`
        }
        break

      case 'directory':
        context += `\n### Directory: ${ref.name}/\n`
        break

      case 'symbol':
        context += `\n### Symbol: ${ref.symbolKind}:${ref.name}\n`
        break

      case 'tab':
        context += `\n### Tab: ${ref.name}\n`
        break
    }
  }
  context += '\n--- End Context ---\n'
  return context
}

/**
 * Extract all references from a message text.
 * Returns array of parsed references.
 */
export function extractReferences(text: string): ParsedReference[] {
  const references: ParsedReference[] = []
  // Match @ followed by non-whitespace characters
  const regex = /@([^\s]+)/g
  let match

  while ((match = regex.exec(text)) !== null) {
    const ref = parseReference(match[0])
    references.push(ref)
  }

  return references
}

/**
 * Resolve all references in a message text.
 */
export async function resolveAllReferences(
  text: string,
  workspacePath: string,
): Promise<ResolvedReference[]> {
  const parsed = extractReferences(text)
  const resolved: ResolvedReference[] = []

  for (const ref of parsed) {
    const result = await resolveReference(ref.raw, workspacePath)
    if (result) {
      resolved.push(result)
    }
  }

  return resolved
}
