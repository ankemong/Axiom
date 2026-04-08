import { useState, useCallback } from 'react'
import type { Workspace } from '../types/workspace'

export function useWorkspace() {
  const [workspace, setWorkspace] = useState<Workspace | null>(null)

  const openWorkspace = useCallback((path: string) => {
    setWorkspace({ path, name: path.split('/').pop() || path, is_open: true })
  }, [])

  const closeWorkspace = useCallback(() => {
    setWorkspace(null)
  }, [])

  return {
    workspace,
    openWorkspace,
    closeWorkspace,
  }
}
