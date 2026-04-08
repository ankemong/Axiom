import { listen } from '@tauri-apps/api/event'
import { IpcClient, type IpcCallOptions } from './base'
import type { AgentEventMessage } from '../../types/ipc'

// Re-export the canonical AgentEvent type for consumers
export type { AgentEvent } from '../../types/ipc'

// Legacy type alias for backward compatibility
export type AgentEventPayload = AgentEventMessage

/**
 * Send a message to the agent runtime.
 *
 * @param conversationId - The conversation/session ID
 * @param messages - Array of chat messages
 * @param options - Optional IPC call options (signal for cancellation, timeout)
 */
export async function sendAgentMessage(
  conversationId: string,
  messages: Array<{ role: string; content: string }>,
  options?: IpcCallOptions
): Promise<void> {
  return IpcClient.callWithAbort<void>(
    'send_agent_message',
    { conversationId, messages },
    options
  )
}

/**
 * Cancel the current agent turn.
 *
 * @param conversationId - The conversation/session ID to cancel
 */
export async function cancelAgentTurn(conversationId: string): Promise<void> {
  return IpcClient.call<void>('cancel_agent_turn', { conversationId })
}

/**
 * Clear the agent runtime state.
 *
 * @param conversationId - The conversation/session ID to clear
 */
export async function clearAgentRuntime(conversationId: string): Promise<void> {
  return IpcClient.call<void>('clear_agent_runtime', { conversationId })
}

/**
 * Listen to agent events from the backend.
 *
 * @param callback - Function to call when an event is received
 * @returns Unsubscribe function
 *
 * @example
 * ```ts
 * const unlisten = await listenToAgentEvents((payload) => {
 *   console.log('Event:', payload.type)
 * })
 * // Later: unlisten()
 * ```
 */
export async function listenToAgentEvents(
  callback: (payload: AgentEventMessage) => void
): Promise<() => void> {
  const unlisten = await listen<AgentEventMessage>('agent_event', (event) => {
    callback(event.payload)
  })
  return unlisten
}
