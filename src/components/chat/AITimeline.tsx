import { useMemo } from 'react'
import { MessageItem } from './MessageItem'
import { ToolCard } from './ToolCard'
import { PatchCard } from './PatchCard'
import { useRuntimeStore } from '../../stores/runtimeStore'

/**
 * AI Timeline component that renders a coherent view of:
 * - Streaming assistant output
 * - Tool activity with real-time status
 * - Patch proposals with apply/reject actions
 * - Diagnostics and failure states
 *
 * Uses runtimeStore as the single source of truth.
 */
export function AITimeline() {
  const messages = useRuntimeStore((s) => s.messages)
  const activeToolCalls = useRuntimeStore((s) => s.activeToolCalls)
  const pendingPatches = useRuntimeStore((s) => s.pendingPatches)
  const isStreaming = useRuntimeStore((s) => s.isStreaming)
  const error = useRuntimeStore((s) => s.error)

  // Convert Map to array for rendering
  const toolCallsArray = useMemo(() => Array.from(activeToolCalls.values()), [activeToolCalls])
  const patchesArray = useMemo(() => Array.from(pendingPatches.values()), [pendingPatches])

  // Separate the last assistant message for streaming tools/patches display
  const lastAssistantIdx = useMemo(() => {
    for (let i = messages.length - 1; i >= 0; i--) {
      if (messages[i].role === 'assistant') return i
    }
    return -1
  }, [messages])

  const historicalMessages = lastAssistantIdx >= 0 ? messages.slice(0, lastAssistantIdx) : messages
  const lastAssistantMessage = lastAssistantIdx >= 0 ? messages[lastAssistantIdx] : null

  if (messages.length === 0 && toolCallsArray.length === 0 && patchesArray.length === 0) {
    return (
      <div className="flex flex-1 items-center justify-center">
        <div className="text-center text-muted-foreground">
          <p className="text-lg font-medium">No messages yet</p>
          <p className="text-sm">Start a conversation with Axiom</p>
        </div>
      </div>
    )
  }

  return (
    <div className="flex-1 overflow-y-auto">
      {/* Historical messages */}
      {historicalMessages.map((message) => (
        <MessageItem key={message.id} message={message} />
      ))}

      {/* Last assistant message with live tool/patch rendering */}
      {lastAssistantMessage && (
        <MessageItem
          key={lastAssistantMessage.id}
          message={lastAssistantMessage}
          isStreaming={isStreaming}
        >
          {/* Active tool calls - rendered outside message content */}
          {toolCallsArray.length > 0 && (
            <div className="mt-3 space-y-2">
              {toolCallsArray.map((toolCall) => (
                <ToolCard key={toolCall.id} toolCall={toolCall} />
              ))}
            </div>
          )}

          {/* Pending patches - rendered outside message content */}
          {patchesArray.length > 0 && (
            <div className="mt-3 space-y-2">
              {patchesArray.map((patch) => (
                <PatchCard key={patch.patchId} patch={patch} />
              ))}
            </div>
          )}
        </MessageItem>
      )}

      {/* Global error display */}
      {error && (
        <div className="mx-6 my-4 rounded-lg border border-red-500/30 bg-red-500/10 px-4 py-3">
          <div className="flex items-center gap-2">
            <span className="text-red-400">⚠</span>
            <span className="text-sm font-medium text-red-400">Error</span>
          </div>
          <p className="mt-1 text-sm text-red-300">{error}</p>
        </div>
      )}

      {/* Streaming indicator when no message yet */}
      {isStreaming && !lastAssistantMessage && (
        <div className="flex items-center gap-2 px-6 py-4 text-muted-foreground">
          <div className="h-2 w-2 animate-pulse rounded-full bg-primary" />
          <span className="text-sm">Thinking...</span>
        </div>
      )}
    </div>
  )
}
