import { describe, it, expect, beforeEach } from 'vitest'
import { useSessionStore } from '../../../../src/stores/sessionStore'
import type { Session } from '../../../../src/types/session'

describe('sessionStore', () => {
  beforeEach(() => {
    useSessionStore.setState({
      sessions: [],
      activeSessionId: null,
      isLoading: false,
    })
  })

  it('should initialize with empty state', () => {
    const state = useSessionStore.getState()
    expect(state.sessions).toEqual([])
    expect(state.activeSessionId).toBeNull()
    expect(state.isLoading).toBe(false)
  })

  it('should add a session and set it as active', () => {
    const session: Session = {
      id: '1',
      name: 'Test Session',
      workspace_path: '/test',
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
    }

    useSessionStore.getState().addSession(session)

    const state = useSessionStore.getState()
    expect(state.sessions).toHaveLength(1)
    expect(state.sessions[0]).toEqual(session)
    expect(state.activeSessionId).toBe('1')
  })

  it('should set sessions list', () => {
    const sessions: Session[] = [
      { id: '1', name: 'A', workspace_path: '/a', created_at: '', updated_at: '' },
      { id: '2', name: 'B', workspace_path: '/b', created_at: '', updated_at: '' },
    ]

    useSessionStore.getState().setSessions(sessions)

    expect(useSessionStore.getState().sessions).toHaveLength(2)
  })

  it('should remove a session and clear active if needed', () => {
    const session: Session = {
      id: '1',
      name: 'Test',
      workspace_path: '/test',
      created_at: '',
      updated_at: '',
    }
    useSessionStore.getState().addSession(session)
    useSessionStore.getState().removeSession('1')

    const state = useSessionStore.getState()
    expect(state.sessions).toHaveLength(0)
    expect(state.activeSessionId).toBeNull()
  })

  it('should toggle loading state', () => {
    useSessionStore.getState().setLoading(true)
    expect(useSessionStore.getState().isLoading).toBe(true)

    useSessionStore.getState().setLoading(false)
    expect(useSessionStore.getState().isLoading).toBe(false)
  })
})
