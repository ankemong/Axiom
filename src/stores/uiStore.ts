import { create } from 'zustand'

export interface UiState {
  sidebarOpen: boolean
  terminalOpen: boolean
  activeDialog: string | null
  leftPanelWidth: number
  rightPanelWidth: number
  leftPanelVisible: boolean
  rightPanelVisible: boolean
}

export interface UiSlice extends UiState {
  toggleSidebar: () => void
  toggleTerminal: () => void
  openDialog: (dialog: string) => void
  closeDialog: () => void
  setLeftPanelWidth: (width: number) => void
  setRightPanelWidth: (width: number) => void
  toggleLeftPanel: () => void
  toggleRightPanel: () => void
  resetPanelWidths: () => void
}

const DEFAULT_LEFT_WIDTH = 320
const DEFAULT_RIGHT_WIDTH = 280

export const useUiStore = create<UiSlice>((set) => ({
  sidebarOpen: true,
  terminalOpen: false,
  activeDialog: null,
  leftPanelWidth: DEFAULT_LEFT_WIDTH,
  rightPanelWidth: DEFAULT_RIGHT_WIDTH,
  leftPanelVisible: true,
  rightPanelVisible: true,

  toggleSidebar: () => set((state) => ({ sidebarOpen: !state.sidebarOpen })),
  toggleTerminal: () => set((state) => ({ terminalOpen: !state.terminalOpen })),
  openDialog: (dialog) => set({ activeDialog: dialog }),
  closeDialog: () => set({ activeDialog: null }),
  setLeftPanelWidth: (width) => set({ leftPanelWidth: width }),
  setRightPanelWidth: (width) => set({ rightPanelWidth: width }),
  toggleLeftPanel: () => set((state) => ({ leftPanelVisible: !state.leftPanelVisible })),
  toggleRightPanel: () => set((state) => ({ rightPanelVisible: !state.rightPanelVisible })),
  resetPanelWidths: () =>
    set({
      leftPanelWidth: DEFAULT_LEFT_WIDTH,
      rightPanelWidth: DEFAULT_RIGHT_WIDTH,
    }),
}))
