/**
 * Application configuration management.
 * Provides type-safe access to configuration values with environment-aware defaults.
 */

import { UI_CONFIG, API_CONFIG, PREVIEW_CONFIG, EDITOR_CONFIG, TERMINAL_CONFIG } from './constants'

/**
 * Feature flags for enabling/disabling features.
 */
export interface FeatureFlags {
  enableVirtualization: boolean
  enableAutoSave: boolean
  enablePreview: boolean
  enableMCP: boolean
  enableTelemetry: boolean
}

/**
 * Application configuration interface.
 */
export interface AppConfig {
  isDev: boolean
  isProd: boolean

  // Feature flags
  features: FeatureFlags

  // Subsystem configs (re-exported from constants for convenience)
  ui: typeof UI_CONFIG
  api: typeof API_CONFIG
  preview: typeof PREVIEW_CONFIG
  editor: typeof EDITOR_CONFIG
  terminal: typeof TERMINAL_CONFIG
}

/**
 * Default feature flags based on environment.
 */
const defaultFeatures: FeatureFlags = {
  enableVirtualization: true,
  enableAutoSave: true,
  enablePreview: true,
  enableMCP: true,
  enableTelemetry: import.meta.env.PROD,
}

/**
 * Application configuration singleton.
 */
export const config: AppConfig = {
  isDev: import.meta.env.DEV,
  isProd: import.meta.env.PROD,

  features: defaultFeatures,

  ui: UI_CONFIG,
  api: API_CONFIG,
  preview: PREVIEW_CONFIG,
  editor: EDITOR_CONFIG,
  terminal: TERMINAL_CONFIG,
}

/**
 * Update feature flags at runtime.
 */
export function setFeatureFlag(flag: keyof FeatureFlags, value: boolean): void {
  config.features[flag] = value
}

/**
 * Check if a feature is enabled.
 */
export function isFeatureEnabled(flag: keyof FeatureFlags): boolean {
  return config.features[flag]
}

/**
 * Get a configuration value with a fallback.
 */
export function getConfigValue<T>(path: string, fallback: T): T {
  const keys = path.split('.')
  let value: unknown = config

  for (const key of keys) {
    if (value && typeof value === 'object' && key in value) {
      value = (value as Record<string, unknown>)[key]
    } else {
      return fallback
    }
  }

  return (value as T) ?? fallback
}

/**
 * Configuration helper for common checks.
 */
export const ConfigHelpers = {
  /**
   * Check if virtualization should be enabled based on message count.
   */
  shouldVirtualize(messageCount: number): boolean {
    return (
      config.features.enableVirtualization && messageCount > config.ui.messages.maxPerPage
    )
  },

  /**
   * Get the appropriate debounce time for a given use case.
   */
  getDebounceTime(type: keyof typeof UI_CONFIG.debounce): number {
    return config.ui.debounce[type]
  },

  /**
   * Check if auto-save should trigger.
   */
  shouldAutoSave(lastChangeTime: number): boolean {
    return (
      config.features.enableAutoSave &&
      Date.now() - lastChangeTime >= config.editor.autoSaveDelay
    )
  },

  /**
   * Get API timeout with optional override.
   */
  getApiTimeout(customTimeout?: number): number {
    return customTimeout ?? config.api.timeout
  },
}
