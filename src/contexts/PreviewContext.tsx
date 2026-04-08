import { createContext, useContext, useEffect, useState, type ReactNode } from 'react'
import { usePreviewStore } from '../stores/previewStore'
import { detectMobileProject, type ProjectStatus } from '../services/ipc/mobile_preview'
import { useWorkspaceStore } from '../stores/workspaceStore'

interface PreviewContextValue {
  hasPreviewSession: boolean
  previewState: string
  previewUrl: string | null
  projectStatus: ProjectStatus | null
  quickActions: QuickAction[]
  lastError: string | null
}

interface QuickAction {
  label: string
  action: string
  icon: string
  priority: 'high' | 'medium' | 'low'
}

const PreviewContext = createContext<PreviewContextValue>({
  hasPreviewSession: false,
  previewState: 'idle',
  previewUrl: null,
  projectStatus: null,
  quickActions: [],
  lastError: null,
})

export function usePreviewContext() {
  return useContext(PreviewContext)
}

export function PreviewContextProvider({ children }: { children: ReactNode }) {
  const { session, projectStatus: storeProjectStatus } = usePreviewStore()
  const { workspace } = useWorkspaceStore()
  const [projectStatus, setProjectStatus] = useState<ProjectStatus | null>(storeProjectStatus)

  // Detect project status when workspace changes
  useEffect(() => {
    if (workspace?.path) {
      detectMobileProject(workspace.path)
        .then(setProjectStatus)
        .catch(() => setProjectStatus(null))
    }
  }, [workspace?.path])

  // Build quick actions based on preview state
  const quickActions = computeQuickActions(session?.status.state || 'idle', projectStatus)

  const value: PreviewContextValue = {
    hasPreviewSession: !!session,
    previewState: session?.status.state || 'idle',
    previewUrl: session?.status.state === 'ready' ? session.status.preview_url || null : null,
    projectStatus,
    quickActions,
    lastError: session?.status.state === 'error' ? session.status.message || null : null,
  }

  return <PreviewContext.Provider value={value}>{children}</PreviewContext.Provider>
}

function computeQuickActions(state: string, projectStatus: ProjectStatus | null): QuickAction[] {
  const actions: QuickAction[] = []

  if (!projectStatus || projectStatus.type === 'no_mobile_project') {
    actions.push({
      label: 'Create Expo project',
      action: 'scaffold_expo',
      icon: '📱',
      priority: 'high',
    })
    return actions
  }

  if (projectStatus.type === 'expo_missing_deps') {
    actions.push({
      label: 'Install missing dependencies',
      action: 'install_deps',
      icon: '📦',
      priority: 'high',
    })
  }

  if (state === 'idle') {
    actions.push({
      label: 'Start preview',
      action: 'start_preview',
      icon: '▶',
      priority: 'high',
    })
  }

  if (state === 'starting' || state === 'building') {
    actions.push({
      label: 'View build logs',
      action: 'show_logs',
      icon: '📋',
      priority: 'medium',
    })
  }

  if (state === 'ready') {
    actions.push({
      label: 'Open QR code',
      action: 'show_qr',
      icon: '📷',
      priority: 'medium',
    })
    actions.push({
      label: 'Restart preview',
      action: 'restart_preview',
      icon: '↻',
      priority: 'low',
    })
  }

  if (state === 'error') {
    actions.push({
      label: 'View error details',
      action: 'show_error',
      icon: '⚠',
      priority: 'high',
    })
    actions.push({
      label: 'Restart preview',
      action: 'restart_preview',
      icon: '↻',
      priority: 'medium',
    })
    actions.push({
      label: 'Check environment',
      action: 'check_env',
      icon: '🔍',
      priority: 'medium',
    })
  }

  return actions
}
