import { create } from 'zustand'
import type { Workspace, FileNode } from '../types/workspace'

interface WorkspaceState {
  workspace: Workspace | null
  fileTree: FileNode | null
  isLoading: boolean

  openWorkspace: (path: string) => void
  closeWorkspace: () => void
  setFileTree: (tree: FileNode | null) => void
  setLoading: (loading: boolean) => void
}

export const useWorkspaceStore = create<WorkspaceState>((set) => ({
  workspace: null,
  fileTree: null,
  isLoading: false,

  openWorkspace: (path) =>
    set({
      workspace: { path, name: path.split(/[/\\]/).pop() || path, is_open: true },
      fileTree: null,
    }),
  closeWorkspace: () => set({ workspace: null, fileTree: null }),
  setFileTree: (tree) => set({ fileTree: tree }),
  setLoading: (loading) => set({ isLoading: loading }),
}))
