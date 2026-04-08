import { invoke } from '@tauri-apps/api/core'
import type { EnvironmentDoctorReport, OnboardingStatus } from '../../types'

export async function runEnvironmentChecks(): Promise<EnvironmentDoctorReport> {
  return invoke<EnvironmentDoctorReport>('run_environment_checks')
}

export async function getOnboardingStatus(): Promise<OnboardingStatus> {
  return invoke<OnboardingStatus>('get_onboarding_status')
}

export async function completeOnboarding(): Promise<void> {
  return invoke<void>('complete_onboarding')
}
