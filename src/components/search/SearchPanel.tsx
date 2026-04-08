import { useState, useCallback, useEffect, useRef } from 'react'
import { cn } from '../../lib/utils'
import { useSessionStore } from '../../stores/sessionStore'
import { useEditorStore } from '../../stores/editorStore'
import { searchWorkspace, type SearchResult, type SearchOptions } from '../../services/search'
import { readFile } from '../../services/ipc/file'
import { detectLanguage } from '../../stores/editorStore'

interface SearchPanelProps {
  onClose?: () => void
}

export function SearchPanel({ onClose }: SearchPanelProps) {
  const [query, setQuery] = useState('')
  const [results, setResults] = useState<SearchResult[]>([])
  const [isSearching, setIsSearching] = useState(false)
  const [selectedIndex, setSelectedIndex] = useState(0)
  const [options, setOptions] = useState<SearchOptions>({
    caseSensitive: false,
    wholeWord: false,
    regex: false,
    includePattern: '',
    excludePattern: '',
    maxResults: 100,
  })

  const inputRef = useRef<HTMLInputElement>(null)
  const { sessions, activeSessionId } = useSessionStore()
  const { openFile, setActiveFile } = useEditorStore()

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  // Focus input on mount
  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  // Search when query changes
  useEffect(() => {
    const search = async () => {
      if (!query.trim() || !workspacePath) {
        setResults([])
        return
      }

      setIsSearching(true)
      try {
        const searchResults = await searchWorkspace(query, workspacePath, options)
        setResults(searchResults)
        setSelectedIndex(0)
      } finally {
        setIsSearching(false)
      }
    }

    const debounce = setTimeout(search, 200)
    return () => clearTimeout(debounce)
  }, [query, workspacePath, options])

  // Handle result selection
  const handleSelectResult = useCallback(async (result: SearchResult) => {
    if (!workspacePath) return

    try {
      const content = await readFile(result.filePath, workspacePath)
      openFile({
        path: result.filePath,
        name: result.filePath.split(/[/\\]/).pop() || result.filePath,
        content: content.content,
        originalContent: content.content,
        language: detectLanguage(result.filePath),
        isDirty: false,
        isLoading: false,
      })
      setActiveFile(result.filePath)
      onClose?.()
    } catch (error) {
      console.error('Failed to open file:', error)
    }
  }, [workspacePath, openFile, setActiveFile, onClose])

  // Keyboard navigation
  const handleKeyDown = useCallback((e: React.KeyboardEvent) => {
    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault()
        setSelectedIndex((prev) => Math.min(prev + 1, results.length - 1))
        break
      case 'ArrowUp':
        e.preventDefault()
        setSelectedIndex((prev) => Math.max(prev - 1, 0))
        break
      case 'Enter':
        e.preventDefault()
        if (results[selectedIndex]) {
          handleSelectResult(results[selectedIndex])
        }
        break
      case 'Escape':
        e.preventDefault()
        onClose?.()
        break
    }
  }, [results, selectedIndex, handleSelectResult, onClose])

  return (
    <div className="flex flex-col h-full">
      {/* Search input */}
      <div className="p-3 border-b border-border">
        <div className="flex items-center gap-2">
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Search in workspace..."
            className="flex-1 rounded-md border border-border bg-background px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
          />
          {isSearching && (
            <span className="text-xs text-muted-foreground">Searching...</span>
          )}
        </div>

        {/* Search options */}
        <div className="flex items-center gap-3 mt-2">
          <label className="flex items-center gap-1 text-xs text-muted-foreground">
            <input
              type="checkbox"
              checked={options.caseSensitive}
              onChange={(e) => setOptions({ ...options, caseSensitive: e.target.checked })}
              className="rounded"
            />
            Case
          </label>
          <label className="flex items-center gap-1 text-xs text-muted-foreground">
            <input
              type="checkbox"
              checked={options.wholeWord}
              onChange={(e) => setOptions({ ...options, wholeWord: e.target.checked })}
              className="rounded"
            />
            Word
          </label>
          <label className="flex items-center gap-1 text-xs text-muted-foreground">
            <input
              type="checkbox"
              checked={options.regex}
              onChange={(e) => setOptions({ ...options, regex: e.target.checked })}
              className="rounded"
            />
            Regex
          </label>
        </div>
      </div>

      {/* Results */}
      <div className="flex-1 overflow-auto">
        {results.length === 0 && query.trim() && !isSearching && (
          <div className="flex items-center justify-center h-32 text-muted-foreground text-sm">
            No results found
          </div>
        )}

        {results.map((result, index) => (
          <div
            key={`${result.filePath}-${result.lineNumber}`}
            className={cn(
              'px-3 py-2 cursor-pointer border-l-2',
              index === selectedIndex
                ? 'bg-accent border-primary'
                : 'border-transparent hover:bg-accent/50',
            )}
            onClick={() => handleSelectResult(result)}
          >
            <div className="flex items-center gap-2">
              <span className="text-xs text-muted-foreground">
                {result.filePath.split(/[/\\]/).pop()}
              </span>
              <span className="text-xs text-muted-foreground">
                :{result.lineNumber}
              </span>
            </div>
            <div className="mt-1 text-sm font-mono truncate">
              {result.lineContent.slice(0, 100)}
            </div>
          </div>
        ))}
      </div>

      {/* Status bar */}
      <div className="px-3 py-2 border-t border-border text-xs text-muted-foreground">
        {results.length > 0 && (
          <span>{results.length} results</span>
        )}
      </div>
    </div>
  )
}
