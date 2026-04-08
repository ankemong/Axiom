import { describe, it, expect, beforeEach } from 'vitest'
import { useSettingsStore } from '../../../../src/stores/settingsStore'

describe('settingsStore', () => {
  beforeEach(() => {
    useSettingsStore.setState({
      theme: 'dark',
      modelProvider: 'anthropic',
      openaiApiKeySet: false,
      anthropicApiKeySet: false,
      defaultModel: null,
      availableModels: [],
      isLoading: false,
    })
  })

  it('should initialize with defaults', () => {
    const state = useSettingsStore.getState()
    expect(state.theme).toBe('dark')
    expect(state.modelProvider).toBe('anthropic')
    expect(state.openaiApiKeySet).toBe(false)
    expect(state.anthropicApiKeySet).toBe(false)
    expect(state.defaultModel).toBeNull()
    expect(state.availableModels).toEqual([])
    expect(state.isLoading).toBe(false)
  })

  it('should update theme', () => {
    useSettingsStore.getState().setTheme('light')
    expect(useSettingsStore.getState().theme).toBe('light')
  })

  it('should update model provider', () => {
    useSettingsStore.getState().setModelProvider('openai')
    expect(useSettingsStore.getState().modelProvider).toBe('openai')
  })

  it('should update OpenAI API key status', () => {
    useSettingsStore.getState().setOpenaiApiKeySet(true)
    expect(useSettingsStore.getState().openaiApiKeySet).toBe(true)
  })

  it('should update Anthropic API key status', () => {
    useSettingsStore.getState().setAnthropicApiKeySet(true)
    expect(useSettingsStore.getState().anthropicApiKeySet).toBe(true)
  })

  it('should update default model', () => {
    useSettingsStore.getState().setDefaultModel('gpt-4o')
    expect(useSettingsStore.getState().defaultModel).toBe('gpt-4o')
  })

  it('should update available models', () => {
    const models = [
      { id: 'test-model', name: 'Test Model', max_tokens: 100000 },
    ]
    useSettingsStore.getState().setAvailableModels(models)
    expect(useSettingsStore.getState().availableModels).toEqual(models)
  })

  it('should update loading state', () => {
    useSettingsStore.getState().setIsLoading(true)
    expect(useSettingsStore.getState().isLoading).toBe(true)
  })
})
