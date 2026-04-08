import { invoke } from '@tauri-apps/api/core'
import type { ProviderHealth, HealthCheckRequest, HealthCheckResponse } from '../../types'

export async function getProviderHealth(): Promise<ProviderHealth | null> {
  return invoke<ProviderHealth | null>('get_provider_health')
}

export async function checkProviderHealth(request: HealthCheckRequest): Promise<HealthCheckResponse> {
  return invoke<HealthCheckResponse>('check_provider_health', { request })
}
