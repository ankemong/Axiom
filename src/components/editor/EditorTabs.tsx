import { useEditorStore } from '../../stores/editorStore'
import { cn } from '../../lib/utils'

export function EditorTabs() {
  const { openFiles, activeFilePath, setActiveFile, closeFile } = useEditorStore()

  if (openFiles.length === 0) return null

  return (
    <div className="flex h-9 items-end border-b border-border bg-tabs overflow-x-auto">
      {openFiles.map((file) => {
        const isActive = file.path === activeFilePath
        return (
          <div
            key={file.path}
            className={cn(
              'group flex h-full min-w-[120px] max-w-[200px] cursor-pointer items-center gap-1 border-r border-border px-3 text-xs transition-colors',
              isActive
                ? 'bg-editor text-foreground'
                : 'bg-tabs text-muted-foreground hover:bg-accent/50 hover:text-foreground',
            )}
            onClick={() => setActiveFile(file.path)}
          >
            {/* File icon */}
            <span className="shrink-0">
              {file.language === 'typescript' || file.language === 'typescriptreact'
                ? '🔷'
                : file.language === 'javascript' || file.language === 'javascriptreact'
                  ? '🟨'
                  : file.language === 'rust'
                    ? '🦀'
                    : file.language === 'python'
                      ? '🐍'
                      : file.language === 'markdown'
                        ? '📝'
                        : '📄'}
            </span>

            {/* File name */}
            <span className="truncate flex-1" title={file.path}>
              {file.name}
            </span>

            {/* Dirty indicator */}
            {file.isDirty && <span className="ml-1 text-primary">●</span>}

            {/* Close button */}
            <button
              className={cn(
                'ml-1 shrink-0 rounded p-0.5 opacity-0 transition-opacity hover:bg-accent',
                isActive && 'opacity-60 hover:opacity-100',
                'group-hover:opacity-100',
              )}
              onClick={(e) => {
                e.stopPropagation()
                closeFile(file.path)
              }}
              aria-label={`关闭 ${file.name}`}
            >
              ✕
            </button>
          </div>
        )
      })}
    </div>
  )
}
