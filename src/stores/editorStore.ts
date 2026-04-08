import { create } from 'zustand'
import type { Diagnostic, CodeAction, DiffHunk } from '../services/diagnostics'
import { applyCodeAction as applyCodeActionImpl } from '../services/diagnostics'
import { useRecoveryStore } from '../services/recovery'

export interface EditorFile {
  path: string
  name: string
  content: string
  originalContent: string
  language: string
  isDirty: boolean
  isLoading: boolean
  diagnostics: Diagnostic[]
  pendingPatches: PendingPatch[]
}

export interface PendingPatch {
  id: string
  hunks: DiffHunk[]
  previewContent: string
  source: 'ai' | 'user'
  createdAt: string
}

interface EditorState {
  openFiles: EditorFile[]
  activeFilePath: string | null
  diagnostics: Map<string, Diagnostic[]>
  codeActions: Map<string, CodeAction[]>

  openFile: (file: Omit<EditorFile, 'diagnostics' | 'pendingPatches'>) => void
  closeFile: (path: string) => void
  setActiveFile: (path: string) => void
  updateContent: (path: string, content: string) => void
  loadFile: (path: string, content: string) => void
  saveFile: (path: string) => void
  closeAllFiles: () => void

  // Diagnostics
  setDiagnostics: (path: string, diagnostics: Diagnostic[]) => void
  clearDiagnostics: (path: string) => void
  getDiagnostics: (path: string) => Diagnostic[]

  // Code actions
  setCodeActions: (path: string, actions: CodeAction[]) => void
  applyCodeAction: (path: string, actionId: string) => boolean

  // Patches
  addPendingPatch: (path: string, patch: PendingPatch) => void
  applyPatch: (path: string, patchId: string) => boolean
  rejectPatch: (path: string, patchId: string) => void
  clearPendingPatches: (path: string) => void
  
  // Recovery integration
  getEditorRecoveryState: () => {
    openFiles: EditorFile[]
    activeFilePath: string | null
  }
}

function detectLanguage(path: string): string {
  const ext = path.split('.').pop()?.toLowerCase() || ''
  const langMap: Record<string, string> = {
    ts: 'typescript',
    tsx: 'typescriptreact',
    js: 'javascript',
    jsx: 'javascriptreact',
    py: 'python',
    rs: 'rust',
    go: 'go',
    java: 'java',
    kt: 'kotlin',
    rb: 'ruby',
    css: 'css',
    scss: 'scss',
    html: 'html',
    json: 'json',
    yaml: 'yaml',
    yml: 'yaml',
    xml: 'xml',
    md: 'markdown',
    sql: 'sql',
    sh: 'shell',
    bash: 'shell',
    toml: 'toml',
    env: 'shell',
    gitignore: 'ignore',
  }
  return langMap[ext] || 'plaintext'
}

// Helper to mark recovery state as dirty
function markDirty() {
  try {
    useRecoveryStore.getState().setDirty(true)
  } catch {
    // Recovery store may not be initialized yet
  }
}

export const useEditorStore = create<EditorState>((set, get) => ({
  openFiles: [],
  activeFilePath: null,
  diagnostics: new Map(),
  codeActions: new Map(),

  openFile: (file) =>
    set((state) => {
      const existing = state.openFiles.find((f) => f.path === file.path)
      if (existing) {
        return { activeFilePath: file.path }
      }
      markDirty()
      return {
        openFiles: [
          ...state.openFiles,
          { ...file, diagnostics: [], pendingPatches: [] },
        ],
        activeFilePath: file.path,
      }
    }),

  closeFile: (path) =>
    set((state) => {
      const newFiles = state.openFiles.filter((f) => f.path !== path)
      let newActive = state.activeFilePath
      if (state.activeFilePath === path) {
        const idx = state.openFiles.findIndex((f) => f.path === path)
        newActive = newFiles[idx]?.path ?? newFiles[idx - 1]?.path ?? null
      }
      // Also clean up diagnostics and code actions
      const newDiagnostics = new Map(state.diagnostics)
      const newCodeActions = new Map(state.codeActions)
      newDiagnostics.delete(path)
      newCodeActions.delete(path)
      markDirty()
      return {
        openFiles: newFiles,
        activeFilePath: newActive,
        diagnostics: newDiagnostics,
        codeActions: newCodeActions,
      }
    }),

  setActiveFile: (path) => set({ activeFilePath: path }),

  updateContent: (path, content) =>
    set((state) => {
      markDirty()
      return {
        openFiles: state.openFiles.map((f) =>
          f.path === path ? { ...f, content, isDirty: content !== f.originalContent } : f,
        ),
      }
    }),

  loadFile: (path, content) =>
    set((state) => ({
      openFiles: state.openFiles.map((f) =>
        f.path === path
          ? { ...f, content, originalContent: content, isDirty: false, isLoading: false }
          : f,
      ),
    })),

  saveFile: (path) =>
    set((state) => ({
      openFiles: state.openFiles.map((f) =>
        f.path === path ? { ...f, originalContent: f.content, isDirty: false } : f,
      ),
    })),

  closeAllFiles: () => {
    markDirty()
    return set({
      openFiles: [],
      activeFilePath: null,
      diagnostics: new Map(),
      codeActions: new Map(),
    })
  },

  // Diagnostics
  setDiagnostics: (path, diagnostics) =>
    set((state) => {
      const newDiagnostics = new Map(state.diagnostics)
      newDiagnostics.set(path, diagnostics)
      return {
        diagnostics: newDiagnostics,
        openFiles: state.openFiles.map((f) =>
          f.path === path ? { ...f, diagnostics } : f,
        ),
      }
    }),

  clearDiagnostics: (path) =>
    set((state) => {
      const newDiagnostics = new Map(state.diagnostics)
      newDiagnostics.delete(path)
      return {
        diagnostics: newDiagnostics,
        openFiles: state.openFiles.map((f) =>
          f.path === path ? { ...f, diagnostics: [] } : f,
        ),
      }
    }),

  getDiagnostics: (path) => {
    return get().diagnostics.get(path) || []
  },

  // Code actions
  setCodeActions: (path, actions) =>
    set((state) => {
      const newCodeActions = new Map(state.codeActions)
      newCodeActions.set(path, actions)
      return { codeActions: newCodeActions }
    }),

  applyCodeAction: (path, actionId) => {
    const actions = get().codeActions.get(path) || []
    const action = actions.find((a) => a.id === actionId)
    if (!action) return false

    const file = get().openFiles.find((f) => f.path === path)
    if (!file) return false

    // Apply the edit
    const newContent = applyCodeActionImpl(file.content, action)

    set((state) => ({
      openFiles: state.openFiles.map((f) =>
        f.path === path
          ? { ...f, content: newContent, isDirty: newContent !== f.originalContent }
          : f,
      ),
    }))
    
    markDirty()
    return true
  },

  // Patches
  addPendingPatch: (path, patch) =>
    set((state) => {
      markDirty()
      return {
        openFiles: state.openFiles.map((f) =>
          f.path === path
            ? { ...f, pendingPatches: [...f.pendingPatches, patch] }
            : f,
        ),
      }
    }),

  applyPatch: (path, patchId) => {
    const file = get().openFiles.find((f) => f.path === path)
    if (!file) return false

    const patch = file.pendingPatches.find((p) => p.id === patchId)
    if (!patch) return false

    set((state) => ({
      openFiles: state.openFiles.map((f) =>
        f.path === path
          ? {
              ...f,
              content: patch.previewContent,
              isDirty: patch.previewContent !== f.originalContent,
              pendingPatches: f.pendingPatches.filter((p) => p.id !== patchId),
            }
          : f,
      ),
    }))
    
    markDirty()
    return true
  },

  rejectPatch: (path, patchId) =>
    set((state) => {
      markDirty()
      return {
        openFiles: state.openFiles.map((f) =>
          f.path === path
            ? { ...f, pendingPatches: f.pendingPatches.filter((p) => p.id !== patchId) }
            : f,
        ),
      }
    }),

  clearPendingPatches: (path) =>
    set((state) => ({
      openFiles: state.openFiles.map((f) =>
        f.path === path ? { ...f, pendingPatches: [] } : f,
      ),
    })),
    
  // Recovery integration
  getEditorRecoveryState: () => {
    const state = get()
    return {
      openFiles: state.openFiles,
      activeFilePath: state.activeFilePath,
    }
  },
}))

export { detectLanguage }
