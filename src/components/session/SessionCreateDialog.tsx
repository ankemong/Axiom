import { useState, useCallback } from 'react'
import { Button } from '../ui/button'
import { Input } from '../ui/input'
import { createSession } from '../../services/ipc/session'
import { useSessionStore } from '../../stores/sessionStore'
import { useWorkspaceStore } from '../../stores/workspaceStore'

interface SessionCreateDialogProps {
  onClose: () => void
}

export function SessionCreateDialog({ onClose }: SessionCreateDialogProps) {
  const [workspacePath, setWorkspacePath] = useState('')
  const [sessionName, setSessionName] = useState('')
  const [isCreating, setIsCreating] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const { addSession } = useSessionStore()
  const { openWorkspace } = useWorkspaceStore()

  const handleCreate = useCallback(async () => {
    if (!workspacePath.trim()) {
      setError('请输入工作区路径')
      return
    }

    setIsCreating(true)
    setError(null)
    try {
      const session = await createSession(workspacePath.trim(), sessionName.trim() || undefined)
      addSession(session)
      openWorkspace(workspacePath.trim())
      onClose()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setIsCreating(false)
    }
  }, [workspacePath, sessionName, addSession, openWorkspace, onClose])

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !isCreating) {
      handleCreate()
    }
    if (e.key === 'Escape') {
      onClose()
    }
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
      onKeyDown={handleKeyDown}
    >
      <div className="w-full max-w-md rounded-lg border border-border bg-card p-6 shadow-xl">
        <h2 className="mb-4 text-lg font-semibold">创建新会话</h2>

        <div className="space-y-4">
          <div className="space-y-2">
            <label className="text-sm font-medium text-muted-foreground">工作区路径</label>
            <Input
              type="text"
              placeholder="例如: /home/user/projects/myapp"
              value={workspacePath}
              onChange={(e) => setWorkspacePath(e.target.value)}
              disabled={isCreating}
              autoFocus
            />
            <p className="text-xs text-muted-foreground">输入项目的根目录路径</p>
          </div>

          <div className="space-y-2">
            <label className="text-sm font-medium text-muted-foreground">会话名称（可选）</label>
            <Input
              type="text"
              placeholder="例如: 重构认证模块"
              value={sessionName}
              onChange={(e) => setSessionName(e.target.value)}
              disabled={isCreating}
            />
          </div>

          {error && (
            <div className="rounded-md border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-400">
              {error}
            </div>
          )}
        </div>

        <div className="mt-6 flex justify-end gap-2">
          <Button variant="outline" onClick={onClose} disabled={isCreating}>
            取消
          </Button>
          <Button onClick={handleCreate} disabled={!workspacePath.trim() || isCreating}>
            {isCreating ? '创建中...' : '创建'}
          </Button>
        </div>
      </div>
    </div>
  )
}
