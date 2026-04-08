// User preferences stored in localStorage
export interface UserPreferences {
  theme: 'light' | 'dark'
  lastWorkspace?: string
  modelProvider?: string
}

const STORAGE_KEY = 'axiom_preferences'

export function loadPreferences(): UserPreferences {
  try {
    const stored = localStorage.getItem(STORAGE_KEY)
    if (stored) {
      return JSON.parse(stored)
    }
  } catch {
    // Ignore parse errors
  }
  return { theme: 'dark' }
}

export function savePreferences(prefs: UserPreferences): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs))
  } catch {
    // Ignore storage errors
  }
}
