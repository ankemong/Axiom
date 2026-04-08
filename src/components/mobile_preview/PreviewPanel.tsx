import { useState, useEffect, useCallback } from 'react'
import { usePreviewStore } from '../../stores/previewStore'
import { PhoneFrame } from '../mobile_preview/PhoneFrame'
import { PreviewStatusBar } from './PreviewStatusBar'
import { PreviewQRPanel } from './PreviewQRPanel'
import { PreviewLogPanel } from './PreviewLogPanel'
import {
  startPreview,
  stopPreview,
  restartPreview,
  generatePreviewQr,
  onPreviewLog,
  onPreviewReady,
  onPreviewStopped,
  onPreviewProcessEnded,
  type UnlistenFn,
} from '../../services/ipc/mobile_preview'
import { cn } from '../../lib/utils'

export function PreviewPanel() {
  const {
    session,
    isPreviewPanelOpen,
    isLoading,
    error,
    setSession,
    updateStatus,
    addLog,
    setQrCode,
    clearSession,
    setLoading,
    setError,
    setPreviewPanelOpen,
  } = usePreviewStore()

  const [projectRoot, setProjectRoot] = useState('')

  // 监听后端事件
  useEffect(() => {
    const listeners: UnlistenFn[] = []

    onPreviewLog(({ log }) => {
      addLog(log)
    }).then((unlisten) => listeners.push(unlisten))

    onPreviewReady(({ url, port }) => {
      updateStatus({ state: 'ready', preview_url: url, port })
      generatePreviewQr(url).then(setQrCode).catch(console.error)
    }).then((unlisten) => listeners.push(unlisten))

    onPreviewStopped(() => {
      clearSession()
    }).then((unlisten) => listeners.push(unlisten))

    onPreviewProcessEnded(() => {
      updateStatus({
        state: 'error',
        message: 'Preview process ended unexpectedly',
        recoverable: true,
      })
    }).then((unlisten) => listeners.push(unlisten))

    return () => {
      listeners.forEach((fn) => fn())
    }
  }, [addLog, updateStatus, setQrCode, clearSession])

  const handleStart = useCallback(async () => {
    if (!projectRoot.trim()) return
    setLoading(true)
    setError(null)
    try {
      const info = await startPreview(projectRoot.trim())
      setSession({
        id: info.session_id,
        port: info.port,
        projectRoot: projectRoot.trim(),
        status: { state: 'starting', message: 'Starting Expo Dev Server...' },
        logs: [],
        qrCode: null,
        isQrVisible: false,
        isLogVisible: true,
      })
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setLoading(false)
    }
  }, [projectRoot, setSession, setLoading, setError])

  const handleStop = useCallback(async () => {
    if (!session) return
    try {
      await stopPreview(session.id)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [session, setError])

  const handleRestart = useCallback(async () => {
    if (!session) return
    setLoading(true)
    try {
      await restartPreview(session.id)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setLoading(false)
    }
  }, [session, setLoading, setError])

  if (!isPreviewPanelOpen) {
    return (
      <div className="flex h-full items-center justify-center bg-muted/30">
        <button
          className="rounded-lg border border-border bg-card px-4 py-2 text-sm text-muted-foreground transition-colors hover:text-foreground"
          onClick={() => setPreviewPanelOpen(true)}
        >
          Open Mobile Preview
        </button>
      </div>
    )
  }

  return (
    <div className="flex h-full flex-col bg-background">
      {/* Header */}
      <div className="flex items-center justify-between border-b border-border px-3 py-2">
        <h3 className="text-sm font-medium">Mobile Preview</h3>
        <div className="flex items-center gap-1">
          {session && (
            <>
              <button
                className="rounded px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
                onClick={handleRestart}
                disabled={isLoading}
              >
                ↻ Restart
              </button>
              <button
                className="rounded px-2 py-1 text-xs text-red-400 hover:bg-destructive/10 hover:text-red-300"
                onClick={handleStop}
                disabled={isLoading}
              >
                ■ Stop
              </button>
            </>
          )}
          <button
            className="rounded px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
            onClick={() => setPreviewPanelOpen(false)}
          >
            ✕
          </button>
        </div>
      </div>

      {/* Content */}
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
        {/* Project root input (shown when no active session) */}
        {!session && (
          <div className="space-y-2">
            <label className="text-xs text-muted-foreground">Project Root</label>
            <input
              type="text"
              className="w-full rounded-md border border-border bg-card px-3 py-1.5 text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-1 focus:ring-primary"
              placeholder="Path to Expo project..."
              value={projectRoot}
              onChange={(e) => setProjectRoot(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && handleStart()}
            />
            <button
              className={cn(
                'w-full rounded-md px-3 py-1.5 text-sm font-medium text-white transition-colors',
                projectRoot.trim()
                  ? 'bg-primary hover:bg-primary/90'
                  : 'bg-muted text-muted-foreground cursor-not-allowed',
              )}
              onClick={handleStart}
              disabled={!projectRoot.trim() || isLoading}
            >
              {isLoading ? 'Starting...' : '▶ Start Preview'}
            </button>
          </div>
        )}

        {/* Phone frame with preview */}
        <div className="flex flex-col items-center gap-2">
          <PhoneFrame className="border-gray-700">
            {session?.status.state === 'ready' && session.status.preview_url ? (
              <iframe
                src={session.status.preview_url}
                className="h-full w-full border-0"
                title="Mobile Preview"
                sandbox="allow-scripts allow-same-origin"
              />
            ) : (
              <div className="flex h-full flex-col items-center justify-center gap-2 bg-muted/50 text-muted-foreground">
                {session?.status.state === 'starting' && (
                  <>
                    <div className="h-6 w-6 animate-spin rounded-full border-2 border-primary border-t-transparent" />
                    <span className="text-xs">Starting...</span>
                  </>
                )}
                {session?.status.state === 'building' && (
                  <>
                    <div className="h-6 w-6 animate-spin rounded-full border-2 border-yellow-500 border-t-transparent" />
                    <span className="text-xs">Building...</span>
                  </>
                )}
                {session?.status.state === 'error' && (
                  <div className="flex flex-col items-center gap-2 px-4">
                    <span className="text-lg text-red-400">⚠</span>
                    <span className="text-xs text-center">{session.status.message}</span>
                    {session.status.recoverable && (
                      <button
                        className="mt-1 rounded bg-primary/20 px-3 py-1 text-xs text-primary hover:bg-primary/30"
                        onClick={handleRestart}
                        disabled={isLoading}
                      >
                        {isLoading ? 'Restarting...' : '↻ Try Again'}
                      </button>
                    )}
                  </div>
                )}
                {!session && <span className="text-xs">No active session</span>}
              </div>
            )}
          </PhoneFrame>

          {/* Status bar */}
          {session && <PreviewStatusBar status={session.status} />}
        </div>

        {/* QR Panel */}
        {session?.status.state === 'ready' && session.status.preview_url && (
          <PreviewQRPanel
            qrCode={session.qrCode}
            url={session.status.preview_url}
            isVisible={session.isQrVisible}
          />
        )}

        {/* Error */}
        {error && (
          <div className="rounded-md border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-400">
            {error}
          </div>
        )}

        {/* Log panel */}
        {session && <PreviewLogPanel logs={session.logs} isVisible={session.isLogVisible} />}
      </div>
    </div>
  )
}
