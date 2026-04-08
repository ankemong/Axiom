import { useState, useEffect } from 'react'
import { recoveryService } from '../../services/recovery'
import { cn } from '../../lib/utils'

interface RecoveryDialogProps {
  onRestore: () => void
  onDismiss: () => void
}

export function RecoveryDialog({ onRestore, onDismiss }: RecoveryDialogProps) {
  const [isVisible, setIsVisible] = useState(false)
  const [recoveryInfo, setRecoveryInfo] = useState<{
    timestamp: string
    sessionId: string | null
  } | null>(null)

  useEffect(() => {
    // Check if there's recovery data
    if (recoveryService.hasRecoveryData()) {
      const info = recoveryService.getRecoveryInfo()
      setRecoveryInfo(info)
      setIsVisible(true)
    }
  }, [])

  const handleRestore = () => {
    setIsVisible(false)
    onRestore()
  }

  const handleDismiss = () => {
    setIsVisible(false)
    recoveryService.clearRecovery()
    onDismiss()
  }

  if (!isVisible || !recoveryInfo) return null

  const formattedTime = new Date(recoveryInfo.timestamp).toLocaleString('zh-CN', {
    dateStyle: 'medium',
    timeStyle: 'short',
  })

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
      <div className="bg-background border border-border rounded-lg shadow-lg p-6 max-w-md w-full mx-4">
        <h2 className="text-lg font-semibold mb-2">发现未保存的工作</h2>
        <p className="text-muted-foreground mb-4">
          检测到上次应用退出时有未保存的工作状态（{formattedTime}）。
          是否恢复上次的工作状态？
        </p>
        
        <div className="bg-muted/50 rounded p-3 mb-4">
          <div className="text-sm">
            <span className="text-muted-foreground">会话: </span>
            <span className="font-mono">{recoveryInfo.sessionId || '未知'}</span>
          </div>
        </div>
        
        <div className="flex justify-end gap-3">
          <button
            onClick={handleDismiss}
            className={cn(
              'px-4 py-2 rounded text-sm',
              'text-muted-foreground hover:bg-accent hover:text-foreground',
              'transition-colors'
            )}
          >
            放弃恢复
          </button>
          <button
            onClick={handleRestore}
            className={cn(
              'px-4 py-2 rounded text-sm',
              'bg-primary text-primary-foreground hover:bg-primary/90',
              'transition-colors'
            )}
          >
            恢复工作状态
          </button>
        </div>
      </div>
    </div>
  )
}
