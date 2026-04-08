/**
 * Global keybinding hook.
 * Listens to keyboard events and executes registered actions.
 */

import { useEffect, useCallback } from 'react'
import { useActionRegistry, matchesKeybinding, type ActionContext } from '../services/actionRegistry'

const isMac = navigator.platform.toUpperCase().indexOf('MAC') >= 0

export type KeybindingContext = ActionContext

/**
 * Hook to set up global keybinding listeners.
 */
export function useGlobalKeybindings(context: KeybindingContext) {
  const actions = useActionRegistry((s) => s.actions)
  const executeAction = useActionRegistry((s) => s.executeAction)

  const handleKeyDown = useCallback(
    (event: KeyboardEvent) => {
      // Don't handle keybindings when typing in input fields
      const target = event.target as HTMLElement
      if (
        target.tagName === 'INPUT' ||
        target.tagName === 'TEXTAREA' ||
        target.isContentEditable
      ) {
        // Allow some keybindings even in input fields
        if (!event.ctrlKey && !event.metaKey) {
          return
        }
      }

      // Find matching action
      for (const [id, action] of actions) {
        const keybinding = isMac && action.keybindingMac ? action.keybindingMac : action.keybinding
        if (!keybinding) continue

        if (matchesKeybinding(event, keybinding, isMac)) {
          // Check if action is available
          if (action.when && !action.when(context)) {
            continue
          }

          // Prevent default and execute
          event.preventDefault()
          event.stopPropagation()
          executeAction(id, context)
          return
        }
      }
    },
    [actions, context, executeAction],
  )

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [handleKeyDown])
}

/**
 * Register default actions.
 */
export function registerDefaultActions() {
  const { registerAction } = useActionRegistry.getState()

  // File actions
  registerAction({
    id: 'file.save',
    title: 'Save File',
    category: 'file',
    description: 'Save the current file',
    icon: '💾',
    keybinding: 'Ctrl+S',
    keybindingMac: 'Cmd+S',
    when: (ctx) => !!ctx.activeFilePath,
    execute: async () => {
      // This will be handled by the editor component
      document.dispatchEvent(new CustomEvent('axiom:save-file'))
    },
  })

  registerAction({
    id: 'file.saveAll',
    title: 'Save All Files',
    category: 'file',
    description: 'Save all open files',
    icon: '💾',
    keybinding: 'Ctrl+Shift+S',
    keybindingMac: 'Cmd+Shift+S',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:save-all'))
    },
  })

  registerAction({
    id: 'file.close',
    title: 'Close File',
    category: 'file',
    description: 'Close the current file',
    icon: '✕',
    keybinding: 'Ctrl+W',
    keybindingMac: 'Cmd+W',
    when: (ctx) => !!ctx.activeFilePath,
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:close-file'))
    },
  })

  // Navigation actions
  registerAction({
    id: 'navigation.goToFile',
    title: 'Go to File...',
    category: 'navigation',
    description: 'Open a file by name',
    icon: '📄',
    keybinding: 'Ctrl+P',
    keybindingMac: 'Cmd+P',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:open-palette', { detail: { mode: 'files' } }))
    },
  })

  registerAction({
    id: 'navigation.goToSymbol',
    title: 'Go to Symbol...',
    category: 'navigation',
    description: 'Navigate to a symbol in the workspace',
    icon: '⚡',
    keybinding: 'Ctrl+Shift+O',
    keybindingMac: 'Cmd+Shift+O',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:open-palette', { detail: { mode: 'symbols' } }))
    },
  })

  registerAction({
    id: 'navigation.goToLine',
    title: 'Go to Line...',
    category: 'navigation',
    description: 'Navigate to a specific line in the current file',
    icon: '↕',
    keybinding: 'Ctrl+G',
    keybindingMac: 'Ctrl+G',
    when: (ctx) => !!ctx.hasEditor,
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:go-to-line'))
    },
  })

  // Search actions
  registerAction({
    id: 'search.find',
    title: 'Find in File',
    category: 'search',
    description: 'Find text in the current file',
    icon: '🔍',
    keybinding: 'Ctrl+F',
    keybindingMac: 'Cmd+F',
    when: (ctx) => !!ctx.hasEditor,
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:find'))
    },
  })

  registerAction({
    id: 'search.findInWorkspace',
    title: 'Find in Workspace',
    category: 'search',
    description: 'Search across all files in the workspace',
    icon: '🔍',
    keybinding: 'Ctrl+Shift+F',
    keybindingMac: 'Cmd+Shift+F',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:open-search'))
    },
  })

  // View actions
  registerAction({
    id: 'view.commandPalette',
    title: 'Show All Commands',
    category: 'view',
    description: 'Open the command palette',
    icon: '⌘',
    keybinding: 'Ctrl+Shift+P',
    keybindingMac: 'Cmd+Shift+P',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:open-palette', { detail: { mode: 'commands' } }))
    },
  })

  registerAction({
    id: 'view.toggleSidebar',
    title: 'Toggle Sidebar',
    category: 'view',
    description: 'Show or hide the sidebar',
    icon: '◧',
    keybinding: 'Ctrl+B',
    keybindingMac: 'Cmd+B',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:toggle-sidebar'))
    },
  })

  registerAction({
    id: 'view.toggleTerminal',
    title: 'Toggle Terminal',
    category: 'view',
    description: 'Show or hide the terminal panel',
    icon: '▶',
    keybinding: 'Ctrl+`',
    keybindingMac: 'Cmd+`',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:toggle-terminal'))
    },
  })

  // Edit actions
  registerAction({
    id: 'edit.undo',
    title: 'Undo',
    category: 'edit',
    description: 'Undo the last action',
    icon: '↶',
    keybinding: 'Ctrl+Z',
    keybindingMac: 'Cmd+Z',
    when: (ctx) => !!ctx.hasEditor,
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:undo'))
    },
  })

  registerAction({
    id: 'edit.redo',
    title: 'Redo',
    category: 'edit',
    description: 'Redo the last undone action',
    icon: '↷',
    keybinding: 'Ctrl+Y',
    keybindingMac: 'Cmd+Shift+Z',
    when: (ctx) => !!ctx.hasEditor,
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:redo'))
    },
  })

  // Terminal actions
  registerAction({
    id: 'terminal.new',
    title: 'New Terminal',
    category: 'terminal',
    description: 'Create a new terminal session',
    icon: '▶',
    keybinding: 'Ctrl+Shift+`',
    keybindingMac: 'Cmd+Shift+`',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:new-terminal'))
    },
  })

  // Help actions
  registerAction({
    id: 'help.keyboardShortcuts',
    title: 'Keyboard Shortcuts',
    category: 'help',
    description: 'View all keyboard shortcuts',
    icon: '?',
    keybinding: 'Ctrl+K Ctrl+S',
    keybindingMac: 'Cmd+K Cmd+S',
    execute: async () => {
      document.dispatchEvent(new CustomEvent('axiom:show-shortcuts'))
    },
  })
}
