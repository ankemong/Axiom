import { cn } from '../../lib/utils'

interface ReferenceChipProps {
  name: string
  type: 'file' | 'directory' | 'lineRange' | 'symbol' | 'tab'
  onRemove: () => void
}

const TYPE_STYLES: Record<string, { icon: string; border: string; bg: string; text: string }> = {
  file: {
    icon: '📄',
    border: 'border-blue-500/30',
    bg: 'bg-blue-500/10',
    text: 'text-blue-400',
  },
  directory: {
    icon: '📁',
    border: 'border-amber-500/30',
    bg: 'bg-amber-500/10',
    text: 'text-amber-400',
  },
  lineRange: {
    icon: '📝',
    border: 'border-green-500/30',
    bg: 'bg-green-500/10',
    text: 'text-green-400',
  },
  symbol: {
    icon: '⚡',
    border: 'border-purple-500/30',
    bg: 'bg-purple-500/10',
    text: 'text-purple-400',
  },
  tab: {
    icon: '📑',
    border: 'border-cyan-500/30',
    bg: 'bg-cyan-500/10',
    text: 'text-cyan-400',
  },
}

export function ReferenceChip({ name, type, onRemove }: ReferenceChipProps) {
  const style = TYPE_STYLES[type] || TYPE_STYLES.file

  return (
    <span
      className={cn(
        'inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-xs font-medium',
        style.border,
        style.bg,
        style.text,
      )}
    >
      <span>{style.icon}</span>
      <span className="max-w-[120px] truncate">{name}</span>
      <button
        className="ml-0.5 rounded-full p-0.5 hover:bg-white/10"
        onClick={onRemove}
        aria-label="Remove reference"
      >
        ✕
      </button>
    </span>
  )
}
