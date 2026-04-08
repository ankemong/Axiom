import { create } from 'zustand'
import type { PreviewState, PreviewLog, ProjectStatus } from '../services/ipc/mobile_preview'

export interface PreviewSession {
  id: string
  port: number
  projectRoot: string
  status: PreviewState
  logs: PreviewLog[]
  qrCode: string | null
  isQrVisible: boolean
  isLogVisible: boolean
}

interface PreviewState_ {
  session: PreviewSession | null
  isPreviewPanelOpen: boolean
  projectStatus: ProjectStatus | null
  isLoading: boolean
  error: string | null

  setPreviewPanelOpen: (open: boolean) => void
  setSession: (session: PreviewSession) => void
  updateStatus: (status: PreviewState) => void
  addLog: (log: PreviewLog) => void
  setQrCode: (qrCode: string) => void
  toggleQrVisible: () => void
  toggleLogVisible: () => void
  clearSession: () => void
  setProjectStatus: (status: ProjectStatus | null) => void
  setLoading: (loading: boolean) => void
  setError: (error: string | null) => void
}

export const usePreviewStore = create<PreviewState_>((set) => ({
  session: null,
  isPreviewPanelOpen: false,
  projectStatus: null,
  isLoading: false,
  error: null,

  setPreviewPanelOpen: (open) => set({ isPreviewPanelOpen: open }),

  setSession: (session) => set({ session, error: null }),

  updateStatus: (status) =>
    set((state) => ({
      session: state.session ? { ...state.session, status } : null,
    })),

  addLog: (log) =>
    set((state) => ({
      session: state.session
        ? { ...state.session, logs: [...state.session.logs, log].slice(-500) }
        : null,
    })),

  setQrCode: (qrCode) =>
    set((state) => ({
      session: state.session ? { ...state.session, qrCode } : null,
    })),

  toggleQrVisible: () =>
    set((state) => ({
      session: state.session ? { ...state.session, isQrVisible: !state.session.isQrVisible } : null,
    })),

  toggleLogVisible: () =>
    set((state) => ({
      session: state.session
        ? { ...state.session, isLogVisible: !state.session.isLogVisible }
        : null,
    })),

  clearSession: () => set({ session: null, error: null }),

  setProjectStatus: (status) => set({ projectStatus: status }),

  setLoading: (loading) => set({ isLoading: loading }),

  setError: (error) => set({ error }),
}))
