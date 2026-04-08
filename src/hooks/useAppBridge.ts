import { useCallback, useEffect } from 'react'
import { useSessionStore } from '../stores/sessionStore'
import { useSettingsStore } from '../stores/settingsStore'
import { listSessions } from '../services/ipc/session'
import { getConfig } from '../services/ipc/config'
import { telemetryService } from '../services/telemetry'
import { recoveryService } from '../services/recovery'

/**
 * Application-level bridge hook for initialization.
 *
 * This hook handles:
 * - Loading sessions list on mount
 * - Loading settings on mount
 * - Applying theme to document
 * - Starting telemetry polling service
 * - Initializing recovery service
 *
 * For conversation-level chat operations, use useChat() which provides:
 * - Message loading and sending
 * - AI response streaming
 * - Tool call and patch handling
 */
export function useAppBridge() {
  const { activeSessionId, setSessions, setActiveSession, setLoading: setSessionLoading } =
    useSessionStore()

  const { setTheme, setModelProvider, setOpenaiApiKeySet, setAnthropicApiKeySet, setDefaultModel } =
    useSettingsStore()

  // Load all sessions on mount
  const loadSessions = useCallback(async () => {
    setSessionLoading(true)
    try {
      const sessionsData = await listSessions()
      setSessions(sessionsData)
      if (sessionsData.length > 0 && !activeSessionId) {
        setActiveSession(sessionsData[0].id)
      }
    } catch (error) {
      console.error('Failed to load sessions:', error)
    } finally {
      setSessionLoading(false)
    }
  }, [activeSessionId, setSessions, setActiveSession, setSessionLoading])

  // Load settings on mount
  const loadSettings = useCallback(async () => {
    try {
      const config = await getConfig()
      setTheme(config.theme as 'light' | 'dark')
      setModelProvider(config.model_provider)
      setOpenaiApiKeySet(config.openai_api_key_set)
      setAnthropicApiKeySet(config.anthropic_api_key_set)
      setDefaultModel(config.default_model)
    } catch (error) {
      console.error('Failed to load settings:', error)
    }
  }, [setTheme, setModelProvider, setOpenaiApiKeySet, setAnthropicApiKeySet, setDefaultModel])

  // Start telemetry service on mount
  const startTelemetry = useCallback(async () => {
    try {
      await telemetryService.start()
    } catch (error) {
      console.warn('Failed to start telemetry service:', error)
    }
  }, [])

  // Initialize recovery service on mount
  const initRecovery = useCallback(async () => {
    try {
      await recoveryService.initialize()
    } catch (error) {
      console.warn('Failed to initialize recovery service:', error)
    }
  }, [])

  // Check for recovery data and optionally restore
  const checkRecovery = useCallback(() => {
    return recoveryService.hasRecoveryData()
  }, [])

  // Apply recovery from saved snapshot
  const applyRecovery = useCallback(async () => {
    const snapshot = await recoveryService.loadSnapshot()
    if (snapshot) {
      return recoveryService.applyRecovery(snapshot)
    }
    return false
  }, [])

  // Clear recovery data
  const clearRecovery = useCallback(() => {
    recoveryService.clearRecovery()
  }, [])

  // Stop services on unmount
  useEffect(() => {
    return () => {
      telemetryService.stop()
      recoveryService.cleanup()
    }
  }, [])

  // Apply theme to document
  useEffect(() => {
    const { theme } = useSettingsStore.getState()
    document.documentElement.classList.toggle('dark', theme === 'dark')
  }, [])

  return {
    loadSessions,
    loadSettings,
    startTelemetry,
    initRecovery,
    checkRecovery,
    applyRecovery,
    clearRecovery,
  }
}
