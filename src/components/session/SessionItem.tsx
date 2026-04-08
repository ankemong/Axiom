import { useState, useCallback } from 'react'
import type { Session } from '../../types/session'
import { deleteSession } from '../../services/ipc/session'
import { useSessionStore } from '../../stores/sessionStore'
import { cn } from '../../lib/utils'

interface SessionItemProps {
  session: Session
  isActive: boolean
  onClick: () => void
}

export function SessionItem({ session, isActive, onClick }: SessionItemProps) {
  const [isDeleting, setIsDeleting] = useState(false)
  const [showConfirm, setShowConfirm] = useState(false)
  const { removeSession, activeSessionId, setActiveSession } = useSessionStore()

  const handleDelete = useCallback(async () => {
    setIsDeleting(true)
    try {
      const success = await deleteSession(session.id)
      if (success) {
        if (activeSessionId === session.id) {
          setActiveSession(null)
        }
        removeSession(session.id)
      }
    } catch (e) {
      console.error('Failed to delete session:', e)
    } finally {
      setIsDeleting(false)
      setShowConfirm(false)
    }
  }, [session.id, activeSessionId, removeSession, setActiveSession])

  const formattedDate = new Date(session.updated_at).toLocaleDateString('zh-CN', {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })

  return (
    <div
      className={cn(
        'group flex cursor-pointer items-center gap-2 border-b border-border/50 px-3 py-2.5 transition-colors',
        isActive ? 'bg-accent/60' : 'hover:bg-accent/30',
      )}
      onClick={onClick}
    >
      <div className="min-w-0 flex-1">
        <div className="truncate text-sm font-medium">{session.name || '未命名会话'}</div>
        <div className="truncate text-xs text-muted-foreground">
          {session.workspace_path.split(/[/\\]/).pop() || session.workspace_path}
        </div>
        <div className="mt-0.5 text-[10px] text-muted-foreground/60">{formattedDate}</div>
      </div>

      {/* Delete button - shown on hover or when active */}
      <button
        className={cn(
          'shrink-0 rounded p-1 text-xs text-muted-foreground opacity-0 transition-all hover:bg-destructive/10 hover:text-destructive',
          (isActive || showConfirm) && 'opacity-100',
          'group-hover:opacity-100',
        )}
        onClick={(e) => {
          e.stopPropagation()
          setShowConfirm(!showConfirm)
        }}
        disabled={isDeleting}
        aria-label="删除会话"
      >
        {isDeleting ? '...' : showConfirm ? '确认?' : '✕'}
      </button>

      {/* Confirm delete */}
      {showConfirm && (
        <div
          className="absolute right-2 top-1/2 z-10 flex -translate-y-1/2 items-center gap-1 rounded border border-border bg-popover p-1 shadow-lg"
          onClick={(e) => e.stopPropagation()}
        >
          <button
            className="rounded px-2 py-0.5 text-xs text-destructive hover:bg-destructive/10"
            onClick={handleDelete}
            disabled={isDeleting}
          >
            {isDeleting ? '删除中...' : '删除'}
          </button>
          <button
            className="rounded px-2 py-0.5 text-xs text-muted-foreground hover:bg-accent"
            onClick={() => setShowConfirm(false)}
          >
            取消
          </button>
        </div>
      )}
    </div>
  )
}
