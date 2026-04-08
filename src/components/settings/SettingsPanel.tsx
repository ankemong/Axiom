import { useState, useEffect } from 'react'
import { useSettingsStore } from '../../stores/settingsStore'
import { getConfig, setConfig, getAvailableModels, validateProviderKey } from '../../services/ipc/config'
import { Button } from '../ui/button'
import { Input } from '../ui/input'
import { cn } from '../../lib/utils'
import { McpManagement } from './McpManagement'
import { EnvironmentDoctor } from './EnvironmentDoctor'
import { ProviderHealth } from './ProviderHealth'

export function SettingsPanel() {
  const {
    theme,
    modelProvider,
    openaiApiKeySet,
    anthropicApiKeySet,
    defaultModel,
    availableModels,
    isLoading,
    setTheme,
    setModelProvider,
    setOpenaiApiKeySet,
    setAnthropicApiKeySet,
    setDefaultModel,
    setAvailableModels,
    setIsLoading,
  } = useSettingsStore()

  const [openaiKeyInput, setOpenaiKeyInput] = useState('')
  const [anthropicKeyInput, setAnthropicKeyInput] = useState('')
  const [validatingKey, setValidatingKey] = useState<string | null>(null)
  const [keyValidationStatus, setKeyValidationStatus] = useState<{ [key: string]: 'success' | 'error' | null }>({})
  const [isSettingsLoaded, setIsSettingsLoaded] = useState(false)

  useEffect(() => {
    loadSettings()
  }, [])

  const loadSettings = async () => {
    try {
      setIsLoading(true)
      const config = await getConfig()
      setTheme(config.theme as 'light' | 'dark')
      setModelProvider(config.model_provider)
      setOpenaiApiKeySet(config.openai_api_key_set)
      setAnthropicApiKeySet(config.anthropic_api_key_set)
      setDefaultModel(config.default_model)
      setIsSettingsLoaded(true)

      if (config.model_provider) {
        await loadAvailableModels(config.model_provider)
      }
    } catch (e) {
      console.error('Failed to load settings:', e)
    } finally {
      setIsLoading(false)
    }
  }

  const loadAvailableModels = async (provider: string) => {
    try {
      const models = await getAvailableModels(provider)
      setAvailableModels(models)
    } catch (e) {
      console.error('Failed to load available models:', e)
    }
  }

  const handleProviderChange = async (provider: string) => {
    try {
      setIsLoading(true)
      await setConfig('model_provider', provider)
      setModelProvider(provider)
      await loadAvailableModels(provider)
    } catch (e) {
      console.error('Failed to change provider:', e)
    } finally {
      setIsLoading(false)
    }
  }

  const handleSaveApiKey = async (provider: string, key: string) => {
    if (!key.trim()) return

    setValidatingKey(provider)
    setKeyValidationStatus(prev => ({ ...prev, [provider]: null }))

    try {
      const isValid = await validateProviderKey(provider, key)

      if (isValid) {
        await setConfig(`${provider}_api_key`, key)
        if (provider === 'openai') {
          setOpenaiApiKeySet(true)
        } else if (provider === 'anthropic') {
          setAnthropicApiKeySet(true)
        }
        setKeyValidationStatus(prev => ({ ...prev, [provider]: 'success' }))

        if (provider === 'openai') {
          setOpenaiKeyInput('')
        } else if (provider === 'anthropic') {
          setAnthropicKeyInput('')
        }
      } else {
        setKeyValidationStatus(prev => ({ ...prev, [provider]: 'error' }))
      }
    } catch (e) {
      console.error('Failed to validate/save API key:', e)
      setKeyValidationStatus(prev => ({ ...prev, [provider]: 'error' }))
    } finally {
      setValidatingKey(null)
    }
  }

  const handleModelChange = async (modelId: string) => {
    try {
      await setConfig('default_model', modelId)
      setDefaultModel(modelId)
    } catch (e) {
      console.error('Failed to change model:', e)
    }
  }

  const handleThemeChange = async (newTheme: 'light' | 'dark') => {
    try {
      await setConfig('theme', newTheme)
      setTheme(newTheme)
    } catch (e) {
      console.error('Failed to change theme:', e)
    }
  }

  if (!isSettingsLoaded && !isLoading) {
    return null
  }

  return (
    <div className="flex h-full flex-col bg-background p-6 overflow-y-auto">
      <h2 className="text-lg font-semibold mb-6">Settings</h2>

      <div className="space-y-8">
        <section className="space-y-4">
          <h3 className="text-sm font-medium text-muted-foreground">Model Provider</h3>
          <div className="grid grid-cols-2 gap-3">
            <button
              className={cn(
                'flex flex-col items-start p-4 rounded-lg border-2 transition-colors',
                modelProvider === 'openai'
                  ? 'border-primary bg-primary/5'
                  : 'border-border hover:border-border/80'
              )}
              onClick={() => handleProviderChange('openai')}
              disabled={isLoading}
            >
              <span className="font-medium">OpenAI</span>
              <span className="text-xs text-muted-foreground mt-1">
                {openaiApiKeySet ? '✓ API key set' : 'API key required'}
              </span>
            </button>
            <button
              className={cn(
                'flex flex-col items-start p-4 rounded-lg border-2 transition-colors',
                modelProvider === 'anthropic'
                  ? 'border-primary bg-primary/5'
                  : 'border-border hover:border-border/80'
              )}
              onClick={() => handleProviderChange('anthropic')}
              disabled={isLoading}
            >
              <span className="font-medium">Anthropic</span>
              <span className="text-xs text-muted-foreground mt-1">
                {anthropicApiKeySet ? '✓ API key set' : 'API key required'}
              </span>
            </button>
          </div>
        </section>

        <section className="space-y-4">
          <h3 className="text-sm font-medium text-muted-foreground">API Keys</h3>

          <div className="space-y-4">
            <div className="space-y-2">
              <label className="text-sm">OpenAI API Key</label>
              <div className="flex gap-2">
                <Input
                  type="password"
                  placeholder="sk-..."
                  value={openaiKeyInput}
                  onChange={(e) => setOpenaiKeyInput(e.target.value)}
                  disabled={isLoading || validatingKey === 'openai'}
                />
                <Button
                  onClick={() => handleSaveApiKey('openai', openaiKeyInput)}
                  disabled={!openaiKeyInput.trim() || isLoading || validatingKey === 'openai'}
                >
                  {validatingKey === 'openai' ? 'Validating...' : 'Save'}
                </Button>
              </div>
              {keyValidationStatus.openai === 'success' && (
                <p className="text-xs text-green-500">✓ API key validated and saved</p>
              )}
              {keyValidationStatus.openai === 'error' && (
                <p className="text-xs text-red-500">✗ Invalid API key</p>
              )}
            </div>

            <div className="space-y-2">
              <label className="text-sm">Anthropic API Key</label>
              <div className="flex gap-2">
                <Input
                  type="password"
                  placeholder="sk-ant-..."
                  value={anthropicKeyInput}
                  onChange={(e) => setAnthropicKeyInput(e.target.value)}
                  disabled={isLoading || validatingKey === 'anthropic'}
                />
                <Button
                  onClick={() => handleSaveApiKey('anthropic', anthropicKeyInput)}
                  disabled={!anthropicKeyInput.trim() || isLoading || validatingKey === 'anthropic'}
                >
                  {validatingKey === 'anthropic' ? 'Validating...' : 'Save'}
                </Button>
              </div>
              {keyValidationStatus.anthropic === 'success' && (
                <p className="text-xs text-green-500">✓ API key validated and saved</p>
              )}
              {keyValidationStatus.anthropic === 'error' && (
                <p className="text-xs text-red-500">✗ Invalid API key</p>
              )}
            </div>
          </div>
        </section>

        {availableModels.length > 0 && (
          <section className="space-y-4">
            <h3 className="text-sm font-medium text-muted-foreground">Default Model</h3>
            <div className="grid gap-2">
              {availableModels.map((model) => (
                <button
                  key={model.id}
                  className={cn(
                    'flex items-center justify-between p-3 rounded-lg border transition-colors',
                    defaultModel === model.id
                      ? 'border-primary bg-primary/5'
                      : 'border-border hover:bg-accent/50'
                  )}
                  onClick={() => handleModelChange(model.id)}
                  disabled={isLoading}
                >
                  <div className="text-left">
                    <span className="font-medium">{model.name}</span>
                    <span className="text-xs text-muted-foreground ml-2">
                      ({model.max_tokens.toLocaleString()} tokens)
                    </span>
                  </div>
                  {defaultModel === model.id && <span className="text-primary">✓</span>}
                </button>
              ))}
            </div>
          </section>
        )}

        <section className="space-y-4">
          <h3 className="text-sm font-medium text-muted-foreground">Appearance</h3>
          <div className="grid grid-cols-2 gap-3">
            <button
              className={cn(
                'p-4 rounded-lg border-2 transition-colors',
                theme === 'light'
                  ? 'border-primary bg-primary/5'
                  : 'border-border hover:border-border/80'
              )}
              onClick={() => handleThemeChange('light')}
              disabled={isLoading}
            >
              <span className="font-medium">Light</span>
            </button>
            <button
              className={cn(
                'p-4 rounded-lg border-2 transition-colors',
                theme === 'dark'
                  ? 'border-primary bg-primary/5'
                  : 'border-border hover:border-border/80'
              )}
              onClick={() => handleThemeChange('dark')}
              disabled={isLoading}
            >
              <span className="font-medium">Dark</span>
            </button>
          </div>
        </section>

        <section className="space-y-4 pt-6 border-t">
          <McpManagement />
        </section>

        <section className="space-y-4 pt-6 border-t">
          <ProviderHealth />
        </section>

        <section className="space-y-4 pt-6 border-t">
          <EnvironmentDoctor />
        </section>
      </div>
    </div>
  )
}
