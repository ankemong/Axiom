import { invoke } from '@tauri-apps/api/core'
import type { AppConfig, ModelInfo } from '../../types'

export async function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>('get_config')
}

export async function setConfig(key: string, value: string): Promise<boolean> {
  return invoke<boolean>('set_config', { key, value })
}

export async function getAvailableModels(providerName: string): Promise<ModelInfo[]> {
  return invoke<ModelInfo[]>('get_available_models', { providerName })
}

export async function validateProviderKey(providerName: string, apiKey: string): Promise<boolean> {
  return invoke<boolean>('validate_provider_key', { providerName, apiKey })
}
