import { useState, useCallback } from 'react'
import type { FileNode } from '../../types/workspace'
import { listFiles } from '../../services/ipc/file'
import { useSessionStore } from '../../stores/sessionStore'
import { cn } from '../../lib/utils'

interface FileTreeProps {
  nodes: FileNode[]
  onSelect: (path: string) => void
  depth?: number
}

export function FileTree({ nodes, onSelect, depth = 0 }: FileTreeProps) {
  return (
    <div>
      {nodes.map((node) => (
        <FileTreeNode key={node.path} node={node} onSelect={onSelect} depth={depth} />
      ))}
    </div>
  )
}

interface FileTreeNodeProps {
  node: FileNode
  onSelect: (path: string) => void
  depth: number
}

function FileTreeNode({ node, onSelect, depth }: FileTreeNodeProps) {
  const [isExpanded, setIsExpanded] = useState(false)
  const [children, setChildren] = useState<FileNode[] | null>(null)
  const [isLoading, setIsLoading] = useState(false)
  const { sessions, activeSessionId } = useSessionStore()

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  const handleExpand = useCallback(async () => {
    if (!node.children) return

    // If already loaded, just toggle
    if (children !== null) {
      setIsExpanded(!isExpanded)
      return
    }

    // Lazy load children from backend
    setIsLoading(true)
    try {
      const entries = await listFiles(node.path, workspacePath)
      const childNodes: FileNode[] = entries.map((entry) => ({
        name: entry.name,
        path: entry.path,
        type: entry.is_directory ? 'directory' : 'file',
        children: entry.is_directory ? [] : undefined,
      }))
      setChildren(childNodes)
      setIsExpanded(true)
    } catch (e) {
      console.error('Failed to load directory:', e)
    } finally {
      setIsLoading(false)
    }
  }, [node.path, node.children, children, isExpanded, workspacePath])

  const isDirectory = node.type === 'directory'
  const displayChildren = isDirectory ? (children ?? node.children) : undefined

  return (
    <div>
      <div
        className={cn(
          'flex cursor-pointer items-center gap-1 rounded px-2 py-1 text-sm transition-colors',
          isDirectory ? 'font-medium hover:bg-accent/50' : 'hover:bg-accent/30',
        )}
        style={{ paddingLeft: `${depth * 12 + 8}px` }}
        onClick={() => {
          if (isDirectory) {
            handleExpand()
          } else {
            onSelect(node.path)
          }
        }}
        onContextMenu={(e) => {
          e.preventDefault()
          // Context menu will be handled by WorkspacePanel
        }}
      >
        <span className="w-4 text-center text-xs text-muted-foreground">
          {isLoading ? (
            <span className="inline-block h-3 w-3 animate-spin rounded-full border border-primary border-t-transparent" />
          ) : isDirectory ? (
            isExpanded ? (
              '▾'
            ) : (
              '▸'
            )
          ) : (
            ' '
          )}
        </span>
        <span className="truncate">{node.name}</span>
      </div>
      {isDirectory && isExpanded && displayChildren && (
        <FileTree nodes={displayChildren} onSelect={onSelect} depth={depth + 1} />
      )}
    </div>
  )
}
