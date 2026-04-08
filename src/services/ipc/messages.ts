import { invoke } from '@tauri-apps/api/core'

export interface SavedMessage {
  id: string
  session_id: string
  role: string
  content: string
  tool_calls?: Record<string, unknown>[]
  tool_results?: Record<string, unknown>[]
  created_at: string
}

export async function saveMessage(
  sessionId: string,
  role: string,
  content: string,
): Promise<SavedMessage> {
  return invoke<SavedMessage>('save_message', {
    session_id: sessionId,
    role,
    content,
  })
}

export async function getMessages(sessionId: string): Promise<SavedMessage[]> {
  return invoke<SavedMessage[]>('get_messages', { session_id: sessionId })
}
