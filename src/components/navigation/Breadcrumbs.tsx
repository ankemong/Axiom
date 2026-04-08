import { cn } from '../../lib/utils'

interface BreadcrumbItem {
  label: string
  icon?: string
  onClick?: () => void
}

interface BreadcrumbsProps {
  items: BreadcrumbItem[]
  className?: string
}

export function Breadcrumbs({ items, className }: BreadcrumbsProps) {
  return (
    <div className={cn('flex items-center gap-1 text-sm', className)}>
      {items.map((item, index) => (
        <div key={index} className="flex items-center gap-1">
          {index > 0 && (
            <span className="text-muted-foreground/50 select-none">/</span>
          )}
          <button
            className={cn(
              'px-1.5 py-0.5 rounded transition-colors',
              item.onClick
                ? 'hover:bg-accent hover:text-foreground'
                : 'cursor-default'
            )}
            onClick={item.onClick}
            disabled={!item.onClick}
          >
            {item.icon && <span className="mr-1">{item.icon}</span>}
            <span className="truncate max-w-[100px]">{item.label}</span>
          </button>
        </div>
      ))}
    </div>
  )
}

// Hook to generate breadcrumbs from file path
export function useFileBreadcrumbs(filePath: string | null) {
  const items: BreadcrumbItem[] = []

  if (!filePath) return items

  const parts = filePath.split(/[/\\]/)

  for (let i = 0; i < parts.length; i++) {
    const part = parts[i]
    const isFile = i === parts.length - 1

    items.push({
      label: part,
      icon: isFile ? '📄' : '📁',
      // Could add onClick to navigate to directory or show context menu
    })
  }

  return items
}
