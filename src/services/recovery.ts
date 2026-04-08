import { listen } from '@tauri-apps/api/event'

// Recovery state types
export interface RecoverySnapshot {
  version: number
  timestamp: string
  sessionId: string | null
  
  // Editor state
  editor: EditorRecoveryState
  
  // Preview state
  preview: PreviewRecoveryState | null
  
  // Terminal state
  terminal: TerminalRecoveryState | null
  
  // Settings checksum (to detect incompatible recovery)
  settingsChecksum: string
}

export interface EditorRecoveryState {
  openFiles: EditorFileRecovery[]
  activeFilePath: string | null
}

export interface EditorFileRecovery {
  path: string
  name: string
  content: string
  originalContent: string
  language: string
  isDirty: boolean
  pendingPatches: PendingPatchRecovery[]
}

export interface PendingPatchRecovery {
  id: string
  previewContent: string
  source: 'ai' | 'user'
  createdAt: string
}

export interface PreviewRecoveryState {
  target: 'web' | 'ios' | 'android'
  port: number
  url: string | null
  projectRoot: string
}

export interface TerminalRecoveryState {
  activeSessions: string[]
}

// Recovery store using Zustand
import { create } from 'zustand'

interface RecoveryState {
  lastSnapshot: RecoverySnapshot | null
  isDirty: boolean
  isRecovering: boolean
  lastSaveTime: string | null
  autosaveEnabled: boolean
  autosaveInterval: number // milliseconds
  
  // Actions
  setLastSnapshot: (snapshot: RecoverySnapshot) => void
  setDirty: (dirty: boolean) => void
  setRecovering: (recovering: boolean) => void
  setAutosaveEnabled: (enabled: boolean) => void
  setAutosaveInterval: (interval: number) => void
  
  // Recovery operations
  createSnapshot: (
    sessionId: string | null,
    editorState: EditorRecoveryState,
    previewState: PreviewRecoveryState | null,
    terminalState: TerminalRecoveryState | null,
    settingsChecksum: string
  ) => RecoverySnapshot
  
  reset: () => void
}

const RECOVERY_VERSION = 1
const STORAGE_KEY = 'axiom_recovery_snapshot'
const AUTOSAVE_INTERVAL = 30000 // 30 seconds

export const useRecoveryStore = create<RecoveryState>()((set) => ({
  lastSnapshot: null,
  isDirty: false,
  isRecovering: false,
  lastSaveTime: null,
  autosaveEnabled: true,
  autosaveInterval: AUTOSAVE_INTERVAL,
  
  setLastSnapshot: (snapshot) =>
    set({ 
      lastSnapshot: snapshot,
      lastSaveTime: new Date().toISOString(),
      isDirty: false
    }),
  
  setDirty: (dirty) =>
    set({ isDirty: dirty }),
  
  setRecovering: (recovering) =>
    set({ isRecovering: recovering }),
  
  setAutosaveEnabled: (enabled) =>
    set({ autosaveEnabled: enabled }),
  
  setAutosaveInterval: (interval) =>
    set({ autosaveInterval: interval }),
  
  createSnapshot: (sessionId, editorState, previewState, terminalState, settingsChecksum) => {
    const snapshot: RecoverySnapshot = {
      version: RECOVERY_VERSION,
      timestamp: new Date().toISOString(),
      sessionId,
      editor: editorState,
      preview: previewState,
      terminal: terminalState,
      settingsChecksum,
    }
    return snapshot
  },
  
  reset: () =>
    set({ 
      lastSnapshot: null, 
      isDirty: false, 
      lastSaveTime: null 
    }),
}))

// Recovery service
export class RecoveryService {
  private autosaveTimer: number | null = null
  private unlisteners: (() => void)[] = []
  
  async initialize(): Promise<void> {
    // Listen for app shutdown to save state
    const unlistenClose = await listen('tauri://close-requested', () => {
      this.saveSnapshot()
    })
    this.unlisteners.push(unlistenClose)
    
    // Listen for window focus loss to save state
    const unlistenBlur = await listen('tauri://blur', () => {
      if (useRecoveryStore.getState().isDirty) {
        this.saveSnapshot()
      }
    })
    this.unlisteners.push(unlistenBlur)
    
    // Start autosave timer
    this.startAutosave()
    
    // Load last snapshot from storage
    await this.loadSnapshot()
  }
  
  cleanup(): void {
    if (this.autosaveTimer !== null) {
      clearInterval(this.autosaveTimer)
      this.autosaveTimer = null
    }
    this.unlisteners.forEach((unlisten) => unlisten())
    this.unlisteners = []
  }
  
  private startAutosave(): void {
    const { autosaveEnabled, autosaveInterval } = useRecoveryStore.getState()
    
    if (!autosaveEnabled) return
    
    this.autosaveTimer = window.setInterval(() => {
      const { isDirty, isRecovering } = useRecoveryStore.getState()
      if (isDirty && !isRecovering) {
        this.saveSnapshot()
      }
    }, autosaveInterval)
  }
  
  async saveSnapshot(): Promise<void> {
    const store = useRecoveryStore.getState()
    
    // Get current state from all stores
    const { useEditorStore } = await import('../stores/editorStore')
    const { useSessionStore } = await import('../stores/sessionStore')
    const { useRuntimeStore } = await import('../stores/runtimeStore')
    const { useSettingsStore } = await import('../stores/settingsStore')
    
    const editorState = useEditorStore.getState()
    const sessionState = useSessionStore.getState()
    const runtimeState = useRuntimeStore.getState()
    const settingsState = useSettingsStore.getState()
    
    // Create editor recovery state
    const editorRecovery: EditorRecoveryState = {
      openFiles: editorState.openFiles.map((f) => ({
        path: f.path,
        name: f.name,
        content: f.content,
        originalContent: f.originalContent,
        language: f.language,
        isDirty: f.isDirty,
        pendingPatches: f.pendingPatches.map((p) => ({
          id: p.id,
          previewContent: p.previewContent,
          source: p.source,
          createdAt: p.createdAt,
        })),
      })),
      activeFilePath: editorState.activeFilePath,
    }
    
    // Create preview recovery state
    const previewRecovery: PreviewRecoveryState | null = runtimeState.previewStatus.url
      ? {
          target: 'web',
          port: runtimeState.previewStatus.port || 19000,
          url: runtimeState.previewStatus.url,
          projectRoot: sessionState.sessions.find((s) => s.id === sessionState.activeSessionId)
            ?.workspace_path || '',
        }
      : null
    
    // Create terminal recovery state
    const terminalRecovery: TerminalRecoveryState | null = {
      activeSessions: [],
    }
    
    // Calculate settings checksum
    const settingsChecksum = this.calculateSettingsChecksum(settingsState)
    
    // Create snapshot
    const snapshot = store.createSnapshot(
      sessionState.activeSessionId,
      editorRecovery,
      previewRecovery,
      terminalRecovery,
      settingsChecksum
    )
    
    // Save to localStorage
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(snapshot))
      store.setLastSnapshot(snapshot)
    } catch (error) {
      console.error('Failed to save recovery snapshot:', error)
    }
  }
  
  async loadSnapshot(): Promise<RecoverySnapshot | null> {
    try {
      const stored = localStorage.getItem(STORAGE_KEY)
      if (!stored) return null
      
      const snapshot: RecoverySnapshot = JSON.parse(stored)
      
      // Validate version
      if (snapshot.version !== RECOVERY_VERSION) {
        console.warn('Recovery snapshot version mismatch, discarding')
        localStorage.removeItem(STORAGE_KEY)
        return null
      }
      
      useRecoveryStore.getState().setLastSnapshot(snapshot)
      return snapshot
    } catch (error) {
      console.error('Failed to load recovery snapshot:', error)
      return null
    }
  }
  
  async applyRecovery(snapshot: RecoverySnapshot): Promise<boolean> {
    const store = useRecoveryStore.getState()
    store.setRecovering(true)
    
    try {
      // Validate settings compatibility
      const { useSettingsStore } = await import('../stores/settingsStore')
      const settingsState = useSettingsStore.getState()
      const currentChecksum = this.calculateSettingsChecksum(settingsState)
      
      if (snapshot.settingsChecksum !== currentChecksum) {
        console.warn('Settings changed since recovery snapshot, some state may be incompatible')
      }
      
      // Restore session
      if (snapshot.sessionId) {
        const { useSessionStore } = await import('../stores/sessionStore')
        useSessionStore.getState().setActiveSession(snapshot.sessionId)
      }
      
      // Restore editor state
      const { useEditorStore } = await import('../stores/editorStore')
      const editorStore = useEditorStore.getState()
      
      // Close all existing files
      editorStore.closeAllFiles()
      
      // Reopen files from snapshot
      for (const file of snapshot.editor.openFiles) {
        editorStore.openFile({
          path: file.path,
          name: file.name,
          content: file.content,
          originalContent: file.originalContent,
          language: file.language,
          isDirty: file.isDirty,
          isLoading: false,
        })
        
        // Restore pending patches
        for (const patch of file.pendingPatches) {
          const { useEditorStore } = await import('../stores/editorStore')
          useEditorStore.getState().addPendingPatch(file.path, {
            id: patch.id,
            hunks: [], // Will need to recompute
            previewContent: patch.previewContent,
            source: patch.source,
            createdAt: patch.createdAt,
          })
        }
      }
      
      // Restore active file
      if (snapshot.editor.activeFilePath) {
        editorStore.setActiveFile(snapshot.editor.activeFilePath)
      }
      
      // Mark recovery complete
      store.setRecovering(false)
      store.setDirty(false)
      
      return true
    } catch (error) {
      console.error('Failed to apply recovery:', error)
      store.setRecovering(false)
      return false
    }
  }
  
  clearRecovery(): void {
    localStorage.removeItem(STORAGE_KEY)
    useRecoveryStore.getState().reset()
  }
  
  private calculateSettingsChecksum(settings: any): string {
    // Simple checksum based on key settings
    const keys = ['modelProvider', 'defaultModel', 'theme']
    const data = keys.map((k) => `${k}:${settings[k] || ''}`).join('|')
    let hash = 0
    for (let i = 0; i < data.length; i++) {
      const char = data.charCodeAt(i)
      hash = ((hash << 5) - hash) + char
      hash = hash & hash
    }
    return hash.toString(16)
  }
  
  hasRecoveryData(): boolean {
    return localStorage.getItem(STORAGE_KEY) !== null
  }
  
  getRecoveryInfo(): { timestamp: string; sessionId: string | null } | null {
    const stored = localStorage.getItem(STORAGE_KEY)
    if (!stored) return null
    
    try {
      const snapshot: RecoverySnapshot = JSON.parse(stored)
      return {
        timestamp: snapshot.timestamp,
        sessionId: snapshot.sessionId,
      }
    } catch {
      return null
    }
  }
}

// Singleton instance
export const recoveryService = new RecoveryService()

// Hook for autosave integration
export function useAutosave() {
  const { isDirty, autosaveEnabled, setDirty } = useRecoveryStore()
  
  const markDirty = () => setDirty(true)
  
  const saveNow = async () => {
    await recoveryService.saveSnapshot()
  }
  
  return {
    isDirty,
    autosaveEnabled,
    markDirty,
    saveNow,
  }
}
