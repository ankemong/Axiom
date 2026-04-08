/**
 * Search service for workspace-wide search.
 */

import { searchFiles } from '../services/ipc/file'

export interface SearchResult {
  filePath: string
  lineNumber: number
  columnNumber: number
  lineContent: string
  matchStart: number
  matchEnd: number
  isFileMatch: boolean
}

export interface SearchOptions {
  caseSensitive: boolean
  wholeWord: boolean
  regex: boolean
  includePattern: string
  excludePattern: string
  maxResults: number
}

const DEFAULT_OPTIONS: SearchOptions = {
  caseSensitive: false,
  wholeWord: false,
  regex: false,
  includePattern: '',
  excludePattern: '',
  maxResults: 100,
}

/**
 * Search for text in workspace files.
 */
export async function searchWorkspace(
  query: string,
  workspacePath: string,
  options: Partial<SearchOptions> = {},
): Promise<SearchResult[]> {
  const opts = { ...DEFAULT_OPTIONS, ...options }
  const results: SearchResult[] = []

  if (!query.trim()) return results

  try {
    const rawResults = await searchFiles('.', workspacePath, query)

    for (const result of rawResults.slice(0, opts.maxResults)) {
      // Find the match position in the line
      const lineLower = result.line_content.toLowerCase()
      const queryLower = query.toLowerCase()
      let matchStart = lineLower.indexOf(queryLower)

      if (opts.caseSensitive) {
        matchStart = result.line_content.indexOf(query)
      }

      if (matchStart >= 0) {
        results.push({
          filePath: result.file_path,
          lineNumber: result.line_number,
          columnNumber: matchStart + 1,
          lineContent: result.line_content,
          matchStart,
          matchEnd: matchStart + query.length,
          isFileMatch: false,
        })
      }
    }
  } catch (error) {
    console.error('Search failed:', error)
  }

  return results
}

/**
 * Search for files by name.
 */
export async function searchFilesByName(
  query: string,
  workspacePath: string,
  maxResults: number = 20,
): Promise<SearchResult[]> {
  const results: SearchResult[] = []

  if (!query.trim()) return results

  try {
    // Use list_files with recursive search
    const files = await findFilesRecursive(workspacePath, query.toLowerCase())
    
    for (const file of files.slice(0, maxResults)) {
      results.push({
        filePath: file.path,
        lineNumber: 0,
        columnNumber: 0,
        lineContent: '',
        matchStart: 0,
        matchEnd: 0,
        isFileMatch: true,
      })
    }
  } catch (error) {
    console.error('File search failed:', error)
  }

  return results
}

async function findFilesRecursive(
  dir: string,
  query: string,
): Promise<Array<{ path: string; name: string }>> {
  const { listFiles } = await import('../services/ipc/file')
  const results: Array<{ path: string; name: string }> = []

  async function scan(directory: string, depth: number): Promise<void> {
    if (depth > 10 || results.length >= 50) return

    try {
      const entries = await listFiles(directory, dir)

      for (const entry of entries) {
        if (results.length >= 50) break

        // Skip hidden and ignored directories
        if (entry.name.startsWith('.') || 
            ['node_modules', 'target', 'dist', 'build'].includes(entry.name)) {
          continue
        }

        // Check if name matches query
        if (entry.name.toLowerCase().includes(query)) {
          results.push({ path: entry.path, name: entry.name })
        }

        // Recurse into directories
        if (entry.is_directory) {
          await scan(entry.path, depth + 1)
        }
      }
    } catch {
      // Ignore errors in subdirectories
    }
  }

  await scan(dir, 0)
  return results
}

/**
 * Build a regex pattern from search options.
 */
export function buildSearchPattern(query: string, options: SearchOptions): RegExp {
  let pattern = query

  if (!options.regex) {
    pattern = pattern.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  }

  if (options.wholeWord) {
    pattern = `\\b${pattern}\\b`
  }

  const flags = options.caseSensitive ? 'g' : 'gi'
  return new RegExp(pattern, flags)
}
