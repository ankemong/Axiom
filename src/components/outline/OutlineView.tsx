import { useState, useCallback, useEffect } from 'react'
import { cn } from '../../lib/utils'
import { useEditorStore } from '../../stores/editorStore'
import type { Symbol, SymbolKind } from '../../services/symbols'

interface OutlineViewProps {
  symbols: Symbol[]
  onSymbolClick: (symbol: Symbol) => void
}

const SYMBOL_ICONS: Record<SymbolKind, string> = {
  function: 'ƒ',
  class: 'C',
  interface: 'I',
  module: 'M',
  variable: 'v',
  constant: 'K',
  enum: 'E',
  enumVariant: 'e',
  typeAlias: 'T',
  macro: '!',
  property: 'p',
  import: '→',
  unknown: '?',
}

const SYMBOL_COLORS: Record<SymbolKind, string> = {
  function: 'text-yellow-400',
  class: 'text-blue-400',
  interface: 'text-cyan-400',
  module: 'text-purple-400',
  variable: 'text-green-400',
  constant: 'text-green-300',
  enum: 'text-orange-400',
  enumVariant: 'text-orange-300',
  typeAlias: 'text-teal-400',
  macro: 'text-pink-400',
  property: 'text-indigo-400',
  import: 'text-muted-foreground',
  unknown: 'text-muted-foreground',
}

export function OutlineView({ symbols, onSymbolClick }: OutlineViewProps) {
  const [expandedContainers, setExpandedContainers] = useState<Set<string>>(new Set())
  const [hoveredSymbol, setHoveredSymbol] = useState<string | null>(null)

  // Group symbols by container
  const groupedSymbols = useCallback(() => {
    const rootSymbols: Symbol[] = []
    const children: Map<string, Symbol[]> = new Map()

    for (const symbol of symbols) {
      if (symbol.container) {
        const containerSymbols = children.get(symbol.container) || []
        containerSymbols.push(symbol)
        children.set(symbol.container, containerSymbols)
      } else {
        rootSymbols.push(symbol)
      }
    }

    return { rootSymbols, children }
  }, [symbols])

  const { rootSymbols, children } = groupedSymbols()

  const toggleContainer = (name: string) => {
    setExpandedContainers((prev) => {
      const next = new Set(prev)
      if (next.has(name)) {
        next.delete(name)
      } else {
        next.add(name)
      }
      return next
    })
  }

  const renderSymbol = (symbol: Symbol, depth: number = 0) => {
    const hasChildren = children.has(symbol.name)
    const isExpanded = expandedContainers.has(symbol.name)
    const icon = SYMBOL_ICONS[symbol.kind]
    const color = SYMBOL_COLORS[symbol.kind]

    return (
      <div key={symbol.id}>
        <div
          className={cn(
            'flex items-center gap-1.5 px-2 py-1 cursor-pointer hover:bg-accent/50',
            hoveredSymbol === symbol.id && 'bg-accent/30',
          )}
          style={{ paddingLeft: `${depth * 12 + 8}px` }}
          onClick={() => {
            if (hasChildren) {
              toggleContainer(symbol.name)
            }
            onSymbolClick(symbol)
          }}
          onMouseEnter={() => setHoveredSymbol(symbol.id)}
          onMouseLeave={() => setHoveredSymbol(null)}
        >
          {/* Expand/collapse indicator */}
          {hasChildren && (
            <span className="text-xs text-muted-foreground w-3">
              {isExpanded ? '▾' : '▸'}
            </span>
          )}
          {!hasChildren && <span className="w-3" />}

          {/* Symbol icon */}
          <span className={cn('text-sm', color)}>{icon}</span>

          {/* Symbol name */}
          <span className="text-sm truncate">{symbol.name}</span>

          {/* Visibility indicator */}
          {symbol.visibility && (
            <span className="text-xs text-muted-foreground ml-auto">
              {symbol.visibility}
            </span>
          )}
        </div>

        {/* Render children */}
        {hasChildren && isExpanded && (
          <div>
            {children.get(symbol.name)?.map((child) => renderSymbol(child, depth + 1))}
          </div>
        )}
      </div>
    )
  }

  if (symbols.length === 0) {
    return (
      <div className="flex items-center justify-center h-32 text-muted-foreground text-sm">
        No symbols found
      </div>
    )
  }

  return (
    <div className="py-1">
      {rootSymbols.map((symbol) => renderSymbol(symbol))}
    </div>
  )
}

// Standalone Outline panel component
export function OutlinePanel() {
  const [symbols, setSymbols] = useState<Symbol[]>([])
  const activeFilePath = useEditorStore((s) => s.activeFilePath)
  const openFiles = useEditorStore((s) => s.openFiles)

  // Get symbols for active file
  useEffect(() => {
    // For now, use placeholder symbols
    // In a real implementation, this would call the symbol service
    if (activeFilePath) {
      const file = openFiles.find((f) => f.path === activeFilePath)
      if (file) {
        // Extract basic symbols from content
        const extractedSymbols = extractSymbolsFromFile(file.content, activeFilePath)
        setSymbols(extractedSymbols)
      }
    } else {
      setSymbols([])
    }
  }, [activeFilePath, openFiles])

  const handleSymbolClick = useCallback((symbol: Symbol) => {
    // In a real implementation, this would scroll the editor to the symbol
    console.log('Navigate to symbol:', symbol)
  }, [])

  return (
    <div className="flex flex-col h-full">
      <div className="px-3 py-2 border-b border-border">
        <h3 className="text-sm font-medium">Outline</h3>
      </div>
      <div className="flex-1 overflow-auto">
        <OutlineView symbols={symbols} onSymbolClick={handleSymbolClick} />
      </div>
    </div>
  )
}

// Simple symbol extraction from file content
function extractSymbolsFromFile(content: string, filePath: string): Symbol[] {
  const symbols: Symbol[] = []
  const lines = content.split('\n')

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const trimmed = line.trim()

    // TypeScript/JavaScript
    const functionMatch = trimmed.match(/(?:export\s+)?(?:async\s+)?function\s+(\w+)/)
    if (functionMatch) {
      symbols.push({
        id: `${filePath}:fn:${functionMatch[1]}`,
        name: functionMatch[1],
        kind: 'function',
        location: {
          path: filePath,
          startLine: i + 1,
          startColumn: line.indexOf(functionMatch[1]) + 1,
          endLine: i + 1,
          endColumn: line.indexOf(functionMatch[1]) + functionMatch[1].length + 1,
        },
      })
    }

    const classMatch = trimmed.match(/(?:export\s+)?class\s+(\w+)/)
    if (classMatch) {
      symbols.push({
        id: `${filePath}:class:${classMatch[1]}`,
        name: classMatch[1],
        kind: 'class',
        location: {
          path: filePath,
          startLine: i + 1,
          startColumn: line.indexOf(classMatch[1]) + 1,
          endLine: i + 1,
          endColumn: line.indexOf(classMatch[1]) + classMatch[1].length + 1,
        },
      })
    }

    const interfaceMatch = trimmed.match(/(?:export\s+)?interface\s+(\w+)/)
    if (interfaceMatch) {
      symbols.push({
        id: `${filePath}:interface:${interfaceMatch[1]}`,
        name: interfaceMatch[1],
        kind: 'interface',
        location: {
          path: filePath,
          startLine: i + 1,
          startColumn: line.indexOf(interfaceMatch[1]) + 1,
          endLine: i + 1,
          endColumn: line.indexOf(interfaceMatch[1]) + interfaceMatch[1].length + 1,
        },
      })
    }

    const constMatch = trimmed.match(/(?:export\s+)?const\s+(\w+)/)
    if (constMatch) {
      symbols.push({
        id: `${filePath}:const:${constMatch[1]}`,
        name: constMatch[1],
        kind: 'constant',
        location: {
          path: filePath,
          startLine: i + 1,
          startColumn: line.indexOf(constMatch[1]) + 1,
          endLine: i + 1,
          endColumn: line.indexOf(constMatch[1]) + constMatch[1].length + 1,
        },
      })
    }
  }

  return symbols
}
