import { useCallback, useEffect, useRef } from 'react'
import { useRuntimeStore } from '../stores/runtimeStore'
import { sendAgentMessage, cancelAgentTurn, listenToAgentEvents, type AgentEventPayload } from '../services/ipc/agent'
import { getMessages as getSavedMessages, saveMessage } from '../services/ipc/messages'
import { extractEvent } from '../types/ipc'
import type { Message } from '../types/message'

/**
 * Unified chat hook that uses the runtime store as single source of truth.
 * This is the canonical hook for conversation-level chat operations.
 *
 * Features:
 * - Loads message history for the conversation
 * - Sends messages and streams AI responses
 * - Persists messages to database
 * - Handles tool calls and patch proposals
 */
export function useChat(conversationId: string) {
  const {
    messages,
    isStreaming,
    isLoading,
    error,
    usage,
    activeToolCalls,
    pendingPatches,
    previewStatus,
    diagnostics,
    setMessages,
    addMessage,
    setStreaming,
    setLoading,
    setError,
    handleAgentEvent,
    clearToolCalls,
    clearPatches,
    reset,
  } = useRuntimeStore()

  const unlistenRef = useRef<(() => void) | null>(null)
  const assistantContentRef = useRef('')
  const currentAssistantIdRef = useRef<string | null>(null)

  // Load message history for the conversation
  const loadHistory = useCallback(async () => {
    if (!conversationId) return
    setLoading(true)
    // Clear previous session state before loading new history
    clearToolCalls()
    clearPatches()
    setError(null)
    try {
      const savedMessages = await getSavedMessages(conversationId)
      const formattedMessages: Message[] = savedMessages.map((m) => ({
        id: m.id,
        session_id: m.session_id,
        role: m.role as Message['role'],
        content: m.content,
        tool_calls: m.tool_calls as Message['tool_calls'],
        tool_results: m.tool_results as Message['tool_results'],
        created_at: m.created_at,
      }))
      setMessages(formattedMessages)
    } catch (err) {
      console.error('Failed to load message history:', err)
    } finally {
      setLoading(false)
    }
  }, [conversationId, setMessages, setLoading, clearToolCalls, clearPatches, setError])

  // Set up agent event listener
  useEffect(() => {
    const setupListener = async () => {
      unlistenRef.current = await listenToAgentEvents((payload: AgentEventPayload) => {
        if (payload.conversation_id !== conversationId) {
          return
        }

        // Extract typed event from payload
        const event = extractEvent(payload)

        // Track assistant content for the final message
        if (event.type === 'text_delta') {
          assistantContentRef.current += event.delta
        }

        // Use unified event handler from runtime store
        handleAgentEvent(event)

        // Save assistant message on turn complete
        if (event.type === 'turn_complete') {
          if (currentAssistantIdRef.current && assistantContentRef.current) {
            // Save to database asynchronously
            saveMessage(conversationId, 'assistant', assistantContentRef.current).catch((err) => {
              console.error('Failed to save assistant message:', err)
            })
          }
          currentAssistantIdRef.current = null
          assistantContentRef.current = ''
          clearToolCalls()
        }

        // Handle cancellation
        if (event.type === 'turn_cancelled' || event.type === 'error') {
          currentAssistantIdRef.current = null
          assistantContentRef.current = ''
          clearToolCalls()
          clearPatches()
        }
      })
    }

    if (conversationId) {
      setupListener()
    }

    return () => {
      if (unlistenRef.current) {
        unlistenRef.current()
        unlistenRef.current = null
      }
    }
  }, [conversationId, handleAgentEvent, clearToolCalls, clearPatches])

  // Load history when conversation changes
  useEffect(() => {
    loadHistory()
  }, [loadHistory])

  // Send a message
  const sendMessage = useCallback(
    async (content: string) => {
      if (isStreaming || !conversationId) return

      // Save user message to database
      const savedMsg = await saveMessage(conversationId, 'user', content)
      const userMessage: Message = {
        id: savedMsg.id,
        session_id: savedMsg.session_id,
        role: 'user',
        content: savedMsg.content,
        created_at: savedMsg.created_at,
      }
      addMessage(userMessage)

      // Create placeholder for assistant response
      const assistantId = crypto.randomUUID()
      currentAssistantIdRef.current = assistantId
      assistantContentRef.current = ''

      const assistantMessage: Message = {
        id: assistantId,
        session_id: conversationId,
        role: 'assistant',
        content: '',
        created_at: new Date().toISOString(),
      }
      addMessage(assistantMessage)
      setStreaming(true)
      setError(null)

      // Build message history for the model
      const chatMessages = [...messages, userMessage]
        .filter((m) => m.role !== 'system')
        .map((m) => ({
          role: m.role,
          content: m.content,
        }))

      try {
        await sendAgentMessage(conversationId, chatMessages)
      } catch (err) {
        console.error('Failed to send agent message:', err)
        setError(err instanceof Error ? err.message : 'Failed to send message')
        setStreaming(false)
        currentAssistantIdRef.current = null
        assistantContentRef.current = ''
      }
    },
    [conversationId, isStreaming, messages, addMessage, setStreaming, setError],
  )

  // Clear conversation
  const clearMessages = useCallback(() => {
    setMessages([])
    setError(null)
    clearToolCalls()
    clearPatches()
  }, [setMessages, setError, clearToolCalls, clearPatches])

  // Reset all state
  const resetConversation = useCallback(() => {
    reset()
    assistantContentRef.current = ''
    currentAssistantIdRef.current = null
  }, [reset])

  // Cancel the current AI response generation
  const cancelMessage = useCallback(async () => {
    if (conversationId && currentAssistantIdRef.current) {
      try {
        await cancelAgentTurn(conversationId)
      } catch (error) {
        console.error('Failed to cancel agent turn:', error)
      }
    }
  }, [conversationId])

  return {
    // Core state
    messages,
    isStreaming,
    isLoadingHistory: isLoading,
    error,
    
    // Runtime projections
    usage,
    activeToolCalls,
    pendingPatches,
    previewStatus,
    diagnostics,
    
    // Actions
    addMessage,
    clearMessages,
    loadHistory,
    sendMessage,
    cancelMessage,
    resetConversation,
  }
}
