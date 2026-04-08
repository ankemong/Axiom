import { useState, useCallback } from 'react'
import type { Session } from '../types/session'

export function useSession() {
  const [activeSession, setActiveSession] = useState<Session | null>(null)

  const selectSession = useCallback((session: Session | null) => {
    setActiveSession(session)
  }, [])

  return {
    activeSession,
    selectSession,
  }
}
