import { useState, useEffect, useCallback } from 'react'
import { SessionCreateDialog } from './SessionCreateDialog'
import { listSessions, createSession } from '../../services/ipc/session'
import { useSessionStore } from '../../stores/sessionStore'
import type { Session } from '../../types/session'
import { cn } from '../../lib/utils'
import { Plus, Settings, HelpCircle, Folder } from '../../components/ui/lucide-react'
import { open as openDialog } from '@tauri-apps/api/dialog'

interface SessionItemProps { 
  session: Session
  isActive: boolean
  onClick: () => void
}

function SessionItem({ session, isActive, onClick }: SessionItemProps) {
  return (
    <div
      className={cn(
        'group relative w-10 h-10 rounded-xl flex items-center justify-center cursor-pointer transition-all duration-200',
        isActive 
          ? 'bg-primary text-primary-foreground shadow-md' 
          : 'hover:bg-muted/80 border border-transparent hover:border-muted-foreground/20'
      )}
      onClick={onClick}
      title={session.name || '未命名会话'}
    >
      <span className={cn(
        'text-sm font-semibold tracking-tight',
        isActive ? 'text-primary-foreground' : 'text-muted-foreground group-hover:text-foreground'
      )}>
        {session.name?.charAt(0).toUpperCase() || 'A'}
      </span>
      {isActive && (
        <div className="absolute -top-0.5 -right-0.5 w-2 h-2 bg-primary rounded-full border-2 border-background" />
      )}
    </div>
  )
}

export function SessionSidebar() {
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

  const handleOpenFolder = useCallback(async () => {
    // TODO: 实现文件夹选择对话框
    // 需要安装 Tauri 对话框插件
    console.log('打开文件夹')
    setShowCreateDialog(true)
  }, [])

  return (
    <div className="w-16 h-full flex flex-col items-center py-3 px-2 border-r border-sidebar-border bg-sidebar">
      {/* Session List */}
      <div className="flex-1 flex flex-col items-center gap-2 w-full">
        {isLoading && sessions.length === 0 && (
          <div className="flex items-center justify-center py-4">
            <div className="h-4 w-4 animate-spin rounded-full border-2 border-primary border-t-transparent" />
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

        {/* Add Session Button */}
        <button
          className="w-10 h-10 rounded-xl flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-muted/80 transition-all duration-200 border border-dashed border-border hover:border-muted-foreground/50 group"
          onClick={handleOpenFolder}
          title="打开文件夹"
        >
          <Plus className="w-5 h-5 transition-transform group-hover:rotate-90" />
        </button>
      </div>

      {/* Footer Actions */}
      <div className="flex flex-col items-center gap-2 pb-1">
        <button 
          className="w-9 h-9 rounded-xl flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-muted/80 transition-all duration-200"
          title="设置"
        >
          <Settings className="w-4 h-4" />
        </button>
        <button 
          className="w-9 h-9 rounded-xl flex items-center justify-center text-muted-foreground hover:text-foreground hover:bg-muted/80 transition-all duration-200"
          title="帮助"
        >
          <HelpCircle className="w-4 h-4" />
        </button>
      </div>

      {showCreateDialog && <SessionCreateDialog onClose={() => setShowCreateDialog(false)} />}
    </div>
  )
}
