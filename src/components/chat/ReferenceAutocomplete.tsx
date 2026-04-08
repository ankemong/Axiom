import { cn } from '../../lib/utils'
import type { ReferenceMatch } from '../../services/referenceResolver'

interface ReferenceAutocompleteProps {
  suggestions: ReferenceMatch[]
  selectedIndex: number
  onSelect: (match: ReferenceMatch) => void
  position: { top: number; left: number }
}

export function ReferenceAutocomplete({
  suggestions,
  selectedIndex,
  onSelect,
  position,
}: ReferenceAutocompleteProps) {
  if (suggestions.length === 0) return null

  return (
    <div
      className="fixed z-50 max-h-60 w-80 overflow-y-auto rounded-md border border-border bg-popover p-1 shadow-lg"
      style={{ top: position.top, left: position.left }}
    >
      {suggestions.map((match, index) => (
        <button
          key={match.path}
          className={cn(
            'flex w-full items-center gap-2 rounded px-2 py-1.5 text-sm transition-colors',
            index === selectedIndex
              ? 'bg-accent text-accent-foreground'
              : 'text-popover-foreground hover:bg-accent',
          )}
          onClick={() => onSelect(match)}
        >
          <span className="text-base">{match.type === 'directory' ? '📁' : '📄'}</span>
          <div className="min-w-0 flex-1 text-left">
            <div className="truncate font-medium">{match.name}</div>
            <div className="truncate text-xs text-muted-foreground">{match.displayPath}</div>
          </div>
          <span className="shrink-0 text-xs text-muted-foreground">
            {match.type === 'directory' ? '目录' : '文件'}
          </span>
        </button>
      ))}
    </div>
  )
}
