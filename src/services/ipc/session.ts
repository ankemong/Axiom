import { invoke } from '@tauri-apps/api/core'
import type { Session } from '../../types/session'

export async function createSession(data: { workspace_path: string; name?: string }): Promise<Session> {
  return invoke<Session>('create_session', { workspacePath: data.workspace_path, name: data.name })
}

export async function listSessions(): Promise<Session[]> {
  return invoke<Session[]>('list_sessions')
}

export async function getSession(sessionId: string): Promise<Session> {
  return invoke<Session>('get_session', { session_id: sessionId })
}

export async function deleteSession(sessionId: string): Promise<boolean> {
  return invoke<boolean>('delete_session', { session_id: sessionId })
}
