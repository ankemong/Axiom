import { useCallback } from 'react'
import { invoke } from '@tauri-apps/api/core'

export function useTauri() {
  const invokeCommand = useCallback(
    async <T>(command: string, args?: Record<string, unknown>): Promise<T> => {
      return invoke<T>(command, args)
    },
    [],
  )

  return {
    invoke: invokeCommand,
  }
}
