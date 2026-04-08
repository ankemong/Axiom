import { SessionList } from '../session/SessionList'
import { WorkspacePanel } from '../workspace/WorkspacePanel'
import { cn } from '../../lib/utils'

type SidebarTab = 'sessions' | 'workspace' | 'settings'

interface SidebarProps {
  activeTab: SidebarTab
  onTabChange: (tab: SidebarTab) => void
}

/**
 * Sidebar component with tabbed navigation.
 * Used as the left panel content in the IDE workbench layout.
 * Note: MainLayout now uses ChatContainer directly for the left AI panel.
 * This component is kept for backward compatibility and potential reuse.
 */
export function Sidebar({ activeTab, onTabChange }: SidebarProps) {
  return (
    <aside className="flex w-72 flex-col border-r border-border bg-card">
      {/* Tab bar */}
      <div className="flex border-b border-border">
        <button
          className={cn(
            'flex-1 px-3 py-2 text-sm font-medium transition-colors',
            activeTab === 'sessions'
              ? 'border-b-2 border-primary text-foreground'
              : 'text-muted-foreground hover:text-foreground',
          )}
          onClick={() => onTabChange('sessions')}
        >
          Sessions
        </button>
        <button
          className={cn(
            'flex-1 px-3 py-2 text-sm font-medium transition-colors',
            activeTab === 'workspace'
              ? 'border-b-2 border-primary text-foreground'
              : 'text-muted-foreground hover:text-foreground',
          )}
          onClick={() => onTabChange('workspace')}
        >
          Workspace
        </button>
      </div>

      {/* Tab content */}
      <div className="flex-1 overflow-hidden">
        {activeTab === 'sessions' ? <SessionList /> : <WorkspacePanel />}
      </div>

      {/* Settings button at bottom */}
      <div className="border-t border-border p-2">
        <button
          className={cn(
            'w-full flex items-center justify-center gap-2 px-3 py-2 rounded-md text-sm font-medium transition-colors',
            activeTab === 'settings'
              ? 'bg-primary/10 text-primary'
              : 'text-muted-foreground hover:bg-accent/50 hover:text-foreground',
          )}
          onClick={() => onTabChange('settings')}
        >
          <svg
            className="w-4 h-4"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
          >
            <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
            <circle cx="12" cy="12" r="3" />
          </svg>
          Settings
        </button>
      </div>
    </aside>
  )
}
