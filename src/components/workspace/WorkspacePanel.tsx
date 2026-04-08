import { useState, useEffect, useCallback } from 'react'
import { useWorkspaceStore } from '../../stores/workspaceStore'
import { useSessionStore } from '../../stores/sessionStore'
import { useEditorStore, detectLanguage } from '../../stores/editorStore'
import type { FileNode } from '../../types/workspace'
import type { FileInfo } from '../../types'
import { listFiles, createFile, deleteFile, renameFile, copyFilePath } from '../../services/ipc/file'
import { cn } from '../../lib/utils'

interface ContextMenuState {
  x: number
  y: number
  targetPath: string
  targetName: string
  isDirectory: boolean
}

/**
 * Workspace panel showing the project file tree.
 * Loads files from the active session's workspace path.
 * Supports context menu for file operations (create, delete, rename, copy path).
 */
export function WorkspacePanel() {
  const { fileTree, setFileTree, setLoading, isLoading } = useWorkspaceStore()
  const { sessions, activeSessionId } = useSessionStore()
  const [error, setError] = useState<string | null>(null)
  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null)
  const [renameInput, setRenameInput] = useState<string | null>(null)
  const [createFileInput, setCreateFileInput] = useState<{
    isDirectory: boolean
    initialName: string
  } | null>(null)

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path

  const loadFileTree = useCallback(async () => {
    if (!workspacePath) return

    setLoading(true)
    setError(null)
    try {
      const entries = await listFiles('.', workspacePath)
      const nodes: FileNode[] = entries.map((entry: FileInfo) => ({
        name: entry.name,
        path: entry.path,
        type: entry.is_directory ? 'directory' : 'file',
        children: entry.is_directory ? [] : undefined,
      }))

      setFileTree({
        name: workspacePath.split(/[/\\]/).pop() || workspacePath,
        path: workspacePath,
        type: 'directory',
        children: nodes,
      })
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setLoading(false)
    }
  }, [workspacePath, setFileTree, setLoading])

  useEffect(() => {
    loadFileTree()
  }, [loadFileTree])

  // Close context menu on outside click
  useEffect(() => {
    if (!contextMenu && !createFileInput) return
    const handler = () => {
      setContextMenu(null)
      setCreateFileInput(null)
    }
    document.addEventListener('click', handler)
    return () => document.removeEventListener('click', handler)
  }, [contextMenu, createFileInput])

  const { openFile } = useEditorStore()

  const handleSelectFile = useCallback(
    (path: string) => {
      const name = path.split(/[/\\]/).pop() || path
      openFile({
        path,
        name,
        content: '',
        originalContent: '',
        language: detectLanguage(path),
        isDirty: false,
        isLoading: true,
      })
    },
    [openFile],
  )

  const handleContextMenu = useCallback(
    (e: React.MouseEvent, targetPath: string, targetName: string, isDirectory: boolean) => {
      e.preventDefault()
      e.stopPropagation()
      setContextMenu({ x: e.clientX, y: e.clientY, targetPath, targetName, isDirectory })
    },
    [],
  )

  const handleDelete = useCallback(async () => {
    if (!contextMenu || !workspacePath) return
    try {
      await deleteFile(contextMenu.targetPath, workspacePath)
      await loadFileTree()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setContextMenu(null)
    }
  }, [contextMenu, workspacePath, loadFileTree])

  const handleRename = useCallback(async () => {
    if (!contextMenu || !renameInput || !workspacePath) return
    const parentDir = contextMenu.targetPath.split(/[/\\]/).slice(0, -1).join('/')
    const newPath = parentDir ? `${parentDir}/${renameInput}` : renameInput
    try {
      await renameFile(contextMenu.targetPath, newPath, workspacePath)
      await loadFileTree()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setContextMenu(null)
      setRenameInput(null)
    }
  }, [contextMenu, renameInput, workspacePath, loadFileTree])

  const handleCreateFile = useCallback(
    async (isDirectory: boolean) => {
      if (!contextMenu || !workspacePath) return
      setContextMenu(null)
      setCreateFileInput({
        isDirectory,
        initialName: isDirectory ? '新文件夹' : '新文件',
      })
    },
    [contextMenu, workspacePath],
  )

  const executeCreateFile = useCallback(async () => {
    if (!contextMenu || !workspacePath || !createFileInput) return
    const targetDir = contextMenu.isDirectory
      ? contextMenu.targetPath
      : contextMenu.targetPath.split(/[/\\]/).slice(0, -1).join('/')
    const fileName = createFileInput.initialName.trim()
    if (!fileName) {
      setCreateFileInput(null)
      return
    }
    const fullPath = `${targetDir}/${fileName}`
    try {
      await createFile(fullPath, workspacePath, createFileInput.isDirectory)
      await loadFileTree()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setCreateFileInput(null)
    }
  }, [contextMenu, workspacePath, createFileInput, loadFileTree])

  const handleCopyPath = useCallback(async () => {
    if (!contextMenu || !workspacePath) return
    try {
      const path = await copyFilePath(contextMenu.targetPath, workspacePath)
      await navigator.clipboard.writeText(path)
    } catch {
      // Fallback
    } finally {
      setContextMenu(null)
    }
  }, [contextMenu, workspacePath])

  if (!workspacePath) {
    return (
      <div className="flex h-full flex-col">
        <div className="border-b border-border px-3 py-2">
          <span className="text-sm font-medium">文件浏览器</span>
        </div>
        <div className="flex flex-1 items-center justify-center p-4 text-center text-sm text-muted-foreground">
          <div>
            <p>未打开项目</p>
            <p className="mt-1 text-xs">通过「文件」→「打开文件夹」选择项目目录</p>
          </div>
        </div>
      </div>
    )
  }

  const projectName = workspacePath.split(/[/\\]/).pop() || workspacePath

  return (
    <div className="flex h-full flex-col">
      {/* Header */}
      <div className="flex items-center justify-between border-b border-border px-3 py-2">
        <span className="text-sm font-medium truncate" title={projectName}>
          {projectName}
        </span>
        <button
          className="rounded px-1.5 py-0.5 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
          onClick={loadFileTree}
          disabled={isLoading}
          aria-label="刷新文件树"
        >
          ↻
        </button>
      </div>

      {/* File tree */}
      <div
        className="flex-1 overflow-y-auto overflow-x-hidden"
        onContextMenu={(e) => {
          e.preventDefault()
          // Root context menu
          setContextMenu({
            x: e.clientX,
            y: e.clientY,
            targetPath: workspacePath,
            targetName: projectName,
            isDirectory: true,
          })
        }}
      >
        {isLoading && !fileTree && (
          <div className="flex items-center justify-center py-8">
            <div className="h-4 w-4 animate-spin rounded-full border-2 border-primary border-t-transparent" />
          </div>
        )}

        {error && (
          <div className="p-3 text-xs text-red-400">
            <p>加载文件树失败</p>
            <p className="mt-1 text-muted-foreground">{error}</p>
          </div>
        )}

        {fileTree && fileTree.children && (
          <FileTreeWithContextMenu
            nodes={fileTree.children}
            onSelect={handleSelectFile}
            onContextMenu={handleContextMenu}
          />
        )}

        {!isLoading && !fileTree && !error && (
          <div className="p-4 text-center text-sm text-muted-foreground">空目录</div>
        )}
      </div>

      {/* Context Menu */}
      {contextMenu && (
        <div
          className="fixed z-50 min-w-[160px] rounded-md border border-border bg-popover p-1 shadow-lg"
          style={{ top: contextMenu.y, left: contextMenu.x }}
          onClick={(e) => e.stopPropagation()}
        >
          <div className="px-3 py-1.5 text-xs text-muted-foreground border-b border-border truncate max-w-[200px]">
            {contextMenu.targetName}
          </div>
          <button
            className="flex w-full items-center gap-2 px-3 py-1.5 text-sm hover:bg-accent rounded"
            onClick={() => handleCreateFile(false)}
          >
            <span>📄</span> 新建文件
          </button>
          <button
            className="flex w-full items-center gap-2 px-3 py-1.5 text-sm hover:bg-accent rounded"
            onClick={() => handleCreateFile(true)}
          >
            <span>📁</span> 新建文件夹
          </button>
          <button
            className="flex w-full items-center gap-2 px-3 py-1.5 text-sm hover:bg-accent rounded"
            onClick={() => {
              setRenameInput(contextMenu.targetName)
            }}
          >
            <span>✏️</span> 重命名
          </button>
          <button
            className="flex w-full items-center gap-2 px-3 py-1.5 text-sm hover:bg-accent rounded"
            onClick={handleCopyPath}
          >
            <span>📋</span> 复制路径
          </button>
          <div className="my-1 border-t border-border" />
          <button
            className="flex w-full items-center gap-2 px-3 py-1.5 text-sm text-destructive hover:bg-destructive/10 rounded"
            onClick={handleDelete}
          >
            <span>🗑️</span> 删除
          </button>
        </div>
      )}

      {/* Rename Dialog */}
      {renameInput && contextMenu && (
        <div className="fixed inset-0 z-[60] flex items-center justify-center bg-black/50">
          <div className="w-72 rounded-lg border border-border bg-card p-4 shadow-xl">
            <h3 className="mb-3 text-sm font-medium">重命名</h3>
            <input
              type="text"
              className="w-full rounded-md border border-border bg-background px-3 py-1.5 text-sm text-foreground focus:outline-none focus:ring-1 focus:ring-primary"
              value={renameInput}
              onChange={(e) => setRenameInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') handleRename()
                if (e.key === 'Escape') {
                  setRenameInput(null)
                  setContextMenu(null)
                }
              }}
              autoFocus
            />
            <div className="mt-3 flex justify-end gap-2">
              <button
                className="rounded px-3 py-1 text-xs text-muted-foreground hover:bg-accent"
                onClick={() => {
                  setRenameInput(null)
                  setContextMenu(null)
                }}
              >
                取消
              </button>
              <button
                className={cn(
                  'rounded px-3 py-1 text-xs text-white',
                  renameInput.trim()
                    ? 'bg-primary hover:bg-primary/90'
                    : 'bg-muted text-muted-foreground cursor-not-allowed',
                )}
                onClick={handleRename}
                disabled={!renameInput.trim()}
              >
                确认
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Create File/Folder Dialog */}
      {createFileInput && (
        <div className="fixed inset-0 z-[60] flex items-center justify-center bg-black/50">
          <div className="w-72 rounded-lg border border-border bg-card p-4 shadow-xl">
            <h3 className="mb-3 text-sm font-medium">
              {createFileInput.isDirectory ? '新建文件夹' : '新建文件'}
            </h3>
            <input
              type="text"
              className="w-full rounded-md border border-border bg-background px-3 py-1.5 text-sm text-foreground focus:outline-none focus:ring-1 focus:ring-primary"
              value={createFileInput.initialName}
              onChange={(e) =>
                setCreateFileInput({
                  ...createFileInput,
                  initialName: e.target.value,
                })
              }
              onKeyDown={(e) => {
                if (e.key === 'Enter') executeCreateFile()
                if (e.key === 'Escape') {
                  setCreateFileInput(null)
                }
              }}
              autoFocus
            />
            <div className="mt-3 flex justify-end gap-2">
              <button
                className="rounded px-3 py-1 text-xs text-muted-foreground hover:bg-accent"
                onClick={() => {
                  setCreateFileInput(null)
                }}
              >
                取消
              </button>
              <button
                className={cn(
                  'rounded px-3 py-1 text-xs text-white',
                  createFileInput.initialName.trim()
                    ? 'bg-primary hover:bg-primary/90'
                    : 'bg-muted text-muted-foreground cursor-not-allowed',
                )}
                onClick={executeCreateFile}
                disabled={!createFileInput.initialName.trim()}
              >
                确认
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}

/** Wrapper component that adds context menu to FileTree nodes */
function FileTreeWithContextMenu({
  nodes,
  onSelect,
  onContextMenu,
  depth = 0,
}: {
  nodes: FileNode[]
  onSelect: (path: string) => void
  onContextMenu: (e: React.MouseEvent, path: string, name: string, isDir: boolean) => void
  depth?: number
}) {
  return (
    <div>
      {nodes.map((node) => (
        <FileTreeNodeWithContext
          key={node.path}
          node={node}
          onSelect={onSelect}
          onContextMenu={onContextMenu}
          depth={depth}
        />
      ))}
    </div>
  )
}

function FileTreeNodeWithContext({
  node,
  onSelect,
  onContextMenu,
  depth,
}: {
  node: FileNode
  onSelect: (path: string) => void
  onContextMenu: (e: React.MouseEvent, path: string, name: string, isDir: boolean) => void
  depth: number
}) {
  const [isExpanded, setIsExpanded] = useState(false)
  const [children, setChildren] = useState<FileNode[] | null>(null)
  const [isLoading, setIsLoading] = useState(false)
  const { sessions, activeSessionId } = useSessionStore()

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  const handleExpand = useCallback(async () => {
    if (children !== null) {
      setIsExpanded(!isExpanded)
      return
    }

    setIsLoading(true)
    try {
      const entries = await listFiles(node.path, workspacePath)
      const childNodes: FileNode[] = entries.map((entry: FileInfo) => ({
        name: entry.name,
        path: entry.path,
        type: entry.is_directory ? 'directory' : 'file',
        children: entry.is_directory ? [] : undefined,
      }))
      setChildren(childNodes)
      setIsExpanded(true)
    } catch {
      // Silently fail
    } finally {
      setIsLoading(false)
    }
  }, [node.path, children, isExpanded, workspacePath])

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
          e.stopPropagation()
          onContextMenu(e, node.path, node.name, isDirectory)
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
        <FileTreeWithContextMenu
          nodes={displayChildren}
          onSelect={onSelect}
          onContextMenu={onContextMenu}
          depth={depth + 1}
        />
      )}
    </div>
  )
}
