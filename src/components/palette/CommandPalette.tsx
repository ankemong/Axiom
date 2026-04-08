import { useState, useCallback, useEffect, useRef, useMemo } from 'react'
import { cn } from '../../lib/utils'
import { useSessionStore } from '../../stores/sessionStore'
import { useEditorStore } from '../../stores/editorStore'
import { searchFilesByName } from '../../services/search'
import { readFile } from '../../services/ipc/file'
import { detectLanguage } from '../../stores/editorStore'

type PaletteMode = 'files' | 'symbols' | 'commands'

interface PaletteItem {
  id: string
  label: string
  description?: string
  icon?: string
  group?: string
}

interface CommandPaletteProps {
  mode?: PaletteMode
  onClose: () => void
}

export function CommandPalette({ mode = 'files', onClose }: CommandPaletteProps) {
  const [query, setQuery] = useState('')
  const [items, setItems] = useState<PaletteItem[]>([])
  const [selectedIndex, setSelectedIndex] = useState(0)
  const [isLoading, setIsLoading] = useState(false)
  const [currentMode, setCurrentMode] = useState<PaletteMode>(mode)

  const inputRef = useRef<HTMLInputElement>(null)
  const { sessions, activeSessionId } = useSessionStore()
  const { openFile, setActiveFile, openFiles } = useEditorStore()

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  // Focus input on mount
  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  // Parse mode prefix from query
  useEffect(() => {
    if (query.startsWith('>')) {
      setCurrentMode('commands')
    } else if (query.startsWith('@')) {
      setCurrentMode('symbols')
    } else {
      setCurrentMode('files')
    }
  }, [query])

  // Fetch items based on mode
  useEffect(() => {
    const fetchItems = async () => {
      setIsLoading(true)

      try {
        if (currentMode === 'files') {
          const cleanQuery = query.replace(/^[>@]/, '').trim()
          if (!cleanQuery || !workspacePath) {
            // Show open files when query is empty
            setItems(
              openFiles.map((f) => ({
                id: f.path,
                label: f.name,
                description: f.path,
                icon: '📄',
              }))
            )
          } else {
            const results = await searchFilesByName(cleanQuery, workspacePath)
            setItems(
              results.map((r) => ({
                id: r.filePath,
                label: r.filePath.split(/[/\\]/).pop() || r.filePath,
                description: r.filePath,
                icon: '📄',
              }))
            )
          }
        } else if (currentMode === 'symbols') {
          // TODO: Integrate with symbol service
          setItems([])
        } else if (currentMode === 'commands') {
          // TODO: Integrate with command registry
          setItems([
            { id: 'save', label: 'Save File', icon: '💾', group: 'File' },
            { id: 'saveAll', label: 'Save All', icon: '💾', group: 'File' },
            { id: 'closeFile', label: 'Close File', icon: '✕', group: 'File' },
            { id: 'search', label: 'Search in Workspace', icon: '🔍', group: 'Search' },
            { id: 'goToFile', label: 'Go to File', icon: '📄', group: 'Navigation' },
            { id: 'goToSymbol', label: 'Go to Symbol', icon: '⚡', group: 'Navigation' },
          ])
        }
      } finally {
        setIsLoading(false)
        setSelectedIndex(0)
      }
    }

    const debounce = setTimeout(fetchItems, 100)
    return () => clearTimeout(debounce)
  }, [query, currentMode, workspacePath, openFiles])

  // Handle item selection
  const handleSelectItem = useCallback(async (item: PaletteItem) => {
    if (currentMode === 'files') {
      try {
        const content = await readFile(item.id, workspacePath)
        openFile({
          path: item.id,
          name: item.label,
          content: content.content,
          originalContent: content.content,
          language: detectLanguage(item.id),
          isDirty: false,
          isLoading: false,
        })
        setActiveFile(item.id)
      } catch (error) {
        console.error('Failed to open file:', error)
      }
    } else if (currentMode === 'commands') {
      // TODO: Execute command
      console.log('Execute command:', item.id)
    }

    onClose()
  }, [currentMode, workspacePath, openFile, setActiveFile, onClose])

  // Keyboard navigation
  const handleKeyDown = useCallback((e: React.KeyboardEvent) => {
    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault()
        setSelectedIndex((prev) => Math.min(prev + 1, items.length - 1))
        break
      case 'ArrowUp':
        e.preventDefault()
        setSelectedIndex((prev) => Math.max(prev - 1, 0))
        break
      case 'Enter':
        e.preventDefault()
        if (items[selectedIndex]) {
          handleSelectItem(items[selectedIndex])
        }
        break
      case 'Escape':
        e.preventDefault()
        onClose()
        break
    }
  }, [items, selectedIndex, handleSelectItem, onClose])

  // Group items
  const groupedItems = useMemo(() => {
    const groups: Record<string, PaletteItem[]> = {}
    for (const item of items) {
      const group = item.group || 'Results'
      groups[group] = groups[group] || []
      groups[group].push(item)
    }
    return groups
  }, [items])

  let itemIndex = 0

  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center pt-[15vh] bg-black/50">
      <div className="w-full max-w-xl rounded-lg border border-border bg-popover shadow-xl">
        {/* Input */}
        <div className="p-2 border-b border-border">
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={
              currentMode === 'files'
                ? 'Search files by name...'
                : currentMode === 'symbols'
                  ? 'Search symbols...'
                  : 'Search commands...'
            }
            className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-primary"
          />
        </div>

        {/* Results */}
        <div className="max-h-[50vh] overflow-auto">
          {isLoading ? (
            <div className="flex items-center justify-center py-8 text-muted-foreground">
              Loading...
            </div>
          ) : items.length === 0 ? (
            <div className="flex items-center justify-center py-8 text-muted-foreground text-sm">
              No results found
            </div>
          ) : (
            Object.entries(groupedItems).map(([group, groupItems]) => (
              <div key={group}>
                <div className="px-3 py-1.5 text-xs font-medium text-muted-foreground bg-muted/30">
                  {group}
                </div>
                {groupItems.map((item) => {
                  const currentIndex = itemIndex++
                  return (
                    <div
                      key={item.id}
                      className={cn(
                        'flex items-center gap-3 px-3 py-2 cursor-pointer',
                        currentIndex === selectedIndex
                          ? 'bg-accent'
                          : 'hover:bg-accent/50'
                      )}
                      onClick={() => handleSelectItem(item)}
                    >
                      {item.icon && <span className="text-base">{item.icon}</span>}
                      <div className="flex-1 min-w-0">
                        <div className="text-sm font-medium truncate">{item.label}</div>
                        {item.description && (
                          <div className="text-xs text-muted-foreground truncate">
                            {item.description}
                          </div>
                        )}
                      </div>
                    </div>
                  )
                })}
              </div>
            ))
          )}
        </div>

        {/* Footer hints */}
        <div className="flex items-center justify-between px-3 py-2 border-t border-border text-xs text-muted-foreground">
          <div className="flex items-center gap-2">
            <span className="px-1.5 py-0.5 rounded bg-muted">↑↓</span>
            <span>Navigate</span>
            <span className="px-1.5 py-0.5 rounded bg-muted">Enter</span>
            <span>Select</span>
            <span className="px-1.5 py-0.5 rounded bg-muted">Esc</span>
            <span>Close</span>
          </div>
          <div className="flex items-center gap-2">
            <span className="px-1.5 py-0.5 rounded bg-muted">@</span>
            <span>Symbols</span>
            <span className="px-1.5 py-0.5 rounded bg-muted">&gt;</span>
            <span>Commands</span>
          </div>
        </div>
      </div>
    </div>
  )
}
