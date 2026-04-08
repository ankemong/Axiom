/**
 * Action registry for centralized command management.
 * 
 * This module provides:
 * - Action registration with metadata
 * - Keyboard shortcut binding
 * - Action execution with context
 * - Command palette integration
 */

import { create } from 'zustand'

export interface Action {
  id: string
  title: string
  category: string
  description?: string
  icon?: string
  keybinding?: string
  keybindingMac?: string
  when?: (context: ActionContext) => boolean
  execute: (context: ActionContext) => void | Promise<void>
}

export interface ActionContext {
  activeFilePath?: string | null
  activeSessionId?: string | null
  isStreaming?: boolean
  hasSelection?: boolean
  hasEditor?: boolean
  [key: string]: unknown
}

interface ActionRegistryState {
  actions: Map<string, Action>
  categories: Map<string, { label: string; order: number }>
  
  registerAction: (action: Action) => void
  unregisterAction: (id: string) => void
  getAction: (id: string) => Action | undefined
  getActionsByCategory: (category: string) => Action[]
  getAvailableActions: (context: ActionContext) => Action[]
  executeAction: (id: string, context: ActionContext) => Promise<void>
  searchActions: (query: string, context: ActionContext) => Action[]
}

export const useActionRegistry = create<ActionRegistryState>((set, get) => ({
  actions: new Map(),
  categories: new Map([
    ['file', { label: 'File', order: 1 }],
    ['edit', { label: 'Edit', order: 2 }],
    ['view', { label: 'View', order: 3 }],
    ['navigation', { label: 'Navigation', order: 4 }],
    ['search', { label: 'Search', order: 5 }],
    ['terminal', { label: 'Terminal', order: 6 }],
    ['help', { label: 'Help', order: 7 }],
  ]),

  registerAction: (action) => {
    set((state) => {
      const actions = new Map(state.actions)
      actions.set(action.id, action)
      return { actions }
    })
  },

  unregisterAction: (id) => {
    set((state) => {
      const actions = new Map(state.actions)
      actions.delete(id)
      return { actions }
    })
  },

  getAction: (id) => {
    return get().actions.get(id)
  },

  getActionsByCategory: (category) => {
    const result: Action[] = []
    for (const action of get().actions.values()) {
      if (action.category === category) {
        result.push(action)
      }
    }
    return result.sort((a, b) => a.title.localeCompare(b.title))
  },

  getAvailableActions: (context) => {
    const result: Action[] = []
    for (const action of get().actions.values()) {
      if (!action.when || action.when(context)) {
        result.push(action)
      }
    }
    return result
  },

  executeAction: async (id, context) => {
    const action = get().getAction(id)
    if (!action) {
      console.warn(`Action not found: ${id}`)
      return
    }

    if (action.when && !action.when(context)) {
      console.warn(`Action not available in current context: ${id}`)
      return
    }

    await action.execute(context)
  },

  searchActions: (query, context) => {
    const queryLower = query.toLowerCase()
    const available = get().getAvailableActions(context)
    
    return available
      .filter((action) => {
        const titleMatch = action.title.toLowerCase().includes(queryLower)
        const categoryMatch = action.category.toLowerCase().includes(queryLower)
        const descMatch = action.description?.toLowerCase().includes(queryLower) ?? false
        return titleMatch || categoryMatch || descMatch
      })
      .sort((a, b) => {
        // Prioritize title matches
        const aTitleMatch = a.title.toLowerCase().includes(queryLower) ? 0 : 1
        const bTitleMatch = b.title.toLowerCase().includes(queryLower) ? 0 : 1
        return aTitleMatch - bTitleMatch
      })
  },
}))

/**
 * Parse a keybinding string into parts.
 */
export function parseKeybinding(keybinding: string): {
  modifiers: string[]
  key: string
} {
  const parts = keybinding.toLowerCase().split('+')
  const modifiers: string[] = []
  let key = ''

  for (const part of parts) {
    if (['ctrl', 'alt', 'shift', 'meta', 'cmd', 'mod'].includes(part)) {
      modifiers.push(part)
    } else {
      key = part
    }
  }

  return { modifiers, key }
}

/**
 * Format a keybinding for display.
 */
export function formatKeybinding(keybinding: string, isMac: boolean = false): string {
  const { modifiers, key } = parseKeybinding(keybinding)
  const parts: string[] = []

  for (const mod of modifiers) {
    if (isMac) {
      switch (mod) {
        case 'ctrl':
          parts.push('⌃')
          break
        case 'alt':
          parts.push('⌥')
          break
        case 'shift':
          parts.push('⇧')
          break
        case 'meta':
        case 'cmd':
        case 'mod':
          parts.push('⌘')
          break
        default:
          parts.push(mod)
      }
    } else {
      parts.push(mod.charAt(0).toUpperCase() + mod.slice(1))
    }
  }

  parts.push(key.toUpperCase())

  return isMac ? parts.join('') : parts.join('+')
}

/**
 * Check if a keyboard event matches a keybinding.
 */
export function matchesKeybinding(
  event: KeyboardEvent,
  keybinding: string,
  isMac: boolean = false,
): boolean {
  const { modifiers, key } = parseKeybinding(keybinding)

  const hasCtrl = event.ctrlKey
  const hasAlt = event.altKey
  const hasShift = event.shiftKey
  const hasMeta = event.metaKey

  for (const mod of modifiers) {
    switch (mod) {
      case 'ctrl':
        if (!hasCtrl) return false
        break
      case 'alt':
        if (!hasAlt) return false
        break
      case 'shift':
        if (!hasShift) return false
        break
      case 'meta':
      case 'cmd':
        if (!hasMeta) return false
        break
      case 'mod':
        if (isMac && !hasMeta) return false
        if (!isMac && !hasCtrl) return false
        break
    }
  }

  // Check if the key matches
  const eventKey = event.key.toLowerCase()
  const eventCode = event.code.toLowerCase()

  // Handle special keys
  if (key === 'escape') return eventKey === 'escape'
  if (key === 'enter') return eventKey === 'enter'
  if (key === 'space') return eventKey === ' '
  if (key === 'tab') return eventKey === 'tab'
  if (key === 'backspace') return eventKey === 'backspace'
  if (key === 'delete') return eventKey === 'delete'
  if (key === 'arrowup') return eventKey === 'arrowup'
  if (key === 'arrowdown') return eventKey === 'arrowdown'
  if (key === 'arrowleft') return eventKey === 'arrowleft'
  if (key === 'arrowright') return eventKey === 'arrowright'

  // Check for letter/number keys
  if (key.length === 1) {
    return eventKey === key || eventCode === `key${key.toUpperCase()}`
  }

  // Check for function keys
  if (key.startsWith('f') && key.length <= 3) {
    return eventKey === key || eventCode === key
  }

  return false
}

/**
 * Get all registered keybindings.
 */
export function getKeybindings(): Map<string, string> {
  const keybindings = new Map<string, string>()
  const actions = useActionRegistry.getState().actions

  for (const [id, action] of actions) {
    if (action.keybinding) {
      keybindings.set(id, action.keybinding)
    }
  }

  return keybindings
}
