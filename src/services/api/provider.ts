// Provider abstraction for frontend
// TODO: Implement provider selection and configuration UI

export type ProviderName = 'anthropic' | 'openai'

export interface ProviderConfig {
  name: ProviderName
  apiKey: string
  model: string
}

export function getDefaultProvider(): ProviderConfig {
  return {
    name: 'anthropic',
    apiKey: '',
    model: 'claude-sonnet-4-20250514',
  }
}
