import { useState, useEffect, useCallback } from 'react'
import { SessionItem } from './SessionItem'
import { Button } from '../ui/button'
import { SessionCreateDialog } from './SessionCreateDialog'
import { listSessions } from '../../services/ipc/session'
import { useSessionStore } from '../../stores/sessionStore'
import type { Session } from '../../types/session'

export function SessionList() {
  const { sessions, activeSessionId, setSessions, setActiveSession, isLoading, setLoading } =
    useSessionStore()
  const [showCreateDialog, setShowCreateDialog] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const loadSessions = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const sessionList = await listSessions()
      setSessions(sessionList)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setLoading(false)
    }
  }, [setSessions, setLoading])

  useEffect(() => {
    loadSessions()
  }, [loadSessions])

  const handleSessionClick = useCallback(
    (sessionId: string) => {
      setActiveSession(sessionId)
    },
    [setActiveSession],
  )

  return (
    <div className="flex h-full flex-col">
      {/* Header with create button */}
      <div className="flex items-center justify-between border-b border-border px-3 py-2">
        <span className="text-sm font-medium">会话</span>
        <Button
          variant="ghost"
          size="sm"
          className="h-7 text-xs"
          onClick={() => setShowCreateDialog(true)}
        >
          + 新建
        </Button>
      </div>

      {/* Session list */}
      <div className="flex-1 overflow-y-auto">
        {isLoading && sessions.length === 0 && (
          <div className="flex items-center justify-center py-8">
            <div className="h-4 w-4 animate-spin rounded-full border-2 border-primary border-t-transparent" />
          </div>
        )}

        {error && (
          <div className="p-3 text-xs text-red-400">
            <p>加载会话失败</p>
            <p className="mt-1 text-muted-foreground">{error}</p>
            <button
              className="mt-2 rounded bg-primary/20 px-2 py-1 text-xs text-primary hover:bg-primary/30"
              onClick={loadSessions}
            >
              重试
            </button>
          </div>
        )}

        {!isLoading && sessions.length === 0 && !error && (
          <div className="flex flex-col items-center justify-center gap-3 py-8 text-center">
            <svg
              className="h-10 w-10 text-muted-foreground/40"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.5"
            >
              <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
            </svg>
            <div>
              <p className="text-sm text-muted-foreground">暂无会话</p>
              <p className="mt-1 text-xs text-muted-foreground/60">点击「+ 新建」创建第一个会话</p>
            </div>
          </div>
        )}

        {sessions.map((session: Session) => (
          <SessionItem
            key={session.id}
            session={session}
            isActive={session.id === activeSessionId}
            onClick={() => handleSessionClick(session.id)}
          />
        ))}
      </div>

      {/* Create dialog */}
      {showCreateDialog && <SessionCreateDialog onClose={() => setShowCreateDialog(false)} />}
    </div>
  )
}
