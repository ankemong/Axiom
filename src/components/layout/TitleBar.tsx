import { useState } from 'react'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { cn } from '../../lib/utils'
import { LayoutGrid, ArrowLeft, ArrowRight, Search, Folder, Bell, Minus, Square, X } from '../../components/ui/lucide-react'

function WindowButton({
  children,
  onClick,
  className,
  variant = 'default',
}: {
  children: React.ReactNode
  onClick: () => void
  className?: string
  variant?: 'default' | 'danger'
}) {
  return (
    <button
      className={cn(
        'w-11 h-7 flex items-center justify-center transition-colors',
        variant === 'default' 
          ? 'hover:bg-muted' 
          : 'hover:bg-destructive hover:text-destructive-foreground',
        className
      )}
      onClick={onClick}
    >
      {children}
    </button>
  )
}

function MenuItem({ children }: { children: React.ReactNode }) {
  return (
    <button className="px-2.5 py-1 text-xs text-muted-foreground hover:text-foreground hover:bg-muted/50 rounded transition-colors">
      {children}
    </button>
  )
}

export function TitleBar() {
  const [isSearching, setIsSearching] = useState(false)

  const handleMinimize = async () => {
    try {
      await getCurrentWindow().minimize()
    } catch {
      /* ignore */
    }
  }

  const handleMaximize = async () => {
    try {
      const win = getCurrentWindow()
      const isMaximized = await win.isMaximized()
      if (isMaximized) {
        await win.unmaximize()
      } else {
        await win.maximize()
      }
    } catch {
      /* ignore */
    }
  }

  const handleClose = async () => {
    try {
      await getCurrentWindow().close()
    } catch {
      /* ignore */
    }
  }

  return (
    <div className="flex flex-col border-b border-border bg-titlebar select-none">
      {/* Top: Menu Bar */}
      <div className="flex h-7 items-center justify-between px-2" data-tauri-drag-region>
        {/* Left: App menu + Menu items */}
        <div className="flex items-center gap-0" data-tauri-drag-region>
          <MenuItem>File</MenuItem>
          <MenuItem>Edit</MenuItem>
          <MenuItem>View</MenuItem>
          <MenuItem>Window</MenuItem>
          <MenuItem>Help</MenuItem>
        </div>

        {/* Right: Window controls */}
        <div className="flex items-center gap-0" data-tauri-drag-region>
          <WindowButton onClick={handleMinimize}>
            <Minus className="w-4 h-4" />
          </WindowButton>
          <WindowButton onClick={handleMaximize}>
            <Square className="w-3.5 h-3.5" />
          </WindowButton>
          <WindowButton onClick={handleClose} variant="danger">
            <X className="w-4 h-4" />
          </WindowButton>
        </div>
      </div>
    </div>
  )
}
