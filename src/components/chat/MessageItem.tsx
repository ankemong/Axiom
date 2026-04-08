import { memo, type ReactNode } from 'react'
import type { Message } from '../../types/message'
import { MarkdownRenderer } from './MarkdownRenderer'
import { CodeBlock } from './CodeBlock'
import { cn } from '../../lib/utils'

interface MessageItemProps {
  message: Message
  isStreaming?: boolean
  children?: ReactNode
}

// Type guards for tool input
interface FileEditInput {
  path?: string
}

function isFileEditInput(input: unknown): input is FileEditInput {
  return typeof input === 'object' && input !== null
}

/**
 * MessageItem renders a single message in the chat timeline.
 * Supports streaming output and nested content (tool cards, patches).
 *
 * Memoized to prevent unnecessary re-renders during streaming.
 */
export const MessageItem = memo(function MessageItem({
  message,
  isStreaming = false,
  children,
}: MessageItemProps) {
  const isUser = message.role === 'user'
  const isAssistant = message.role === 'assistant'
  const hasContent = message.content.trim().length > 0

  return (
    <div
      className={cn(
        'group flex gap-4 px-6 py-4',
        isUser && 'bg-muted/30',
        isAssistant && 'bg-background',
      )}
    >
      {/* Avatar */}
      <div
        className={cn(
          'flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-xs font-bold',
          isUser && 'bg-primary text-primary-foreground',
          isAssistant && 'bg-muted text-muted-foreground',
        )}
      >
        {isUser ? 'U' : 'AI'}
      </div>

      {/* Content */}
      <div className="min-w-0 flex-1 space-y-2">
        {/* Header */}
        <div className="flex items-center gap-2">
          <span className="text-sm font-medium">{isUser ? 'You' : 'Axiom'}</span>
          <span className="text-xs text-muted-foreground">
            {new Date(message.created_at).toLocaleTimeString()}
          </span>
          {isStreaming && (
            <span className="flex items-center gap-1.5 text-xs text-primary">
              <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-primary" />
              Streaming...
            </span>
          )}
        </div>

        {/* Message content */}
        {hasContent && (
          <div className="prose prose-sm dark:prose-invert max-w-none">
            {message.content.includes('```') ? (
              <CodeBlock content={message.content} />
            ) : (
              <MarkdownRenderer content={message.content} />
            )}
          </div>
        )}

        {/* Nested content (tool cards, patches, etc.) */}
        {children}

        {/* Legacy tool calls from message object - for backward compatibility */}
        {message.tool_calls && message.tool_calls.length > 0 && !children && (
          <div className="mt-2 space-y-2">
            {message.tool_calls.map((toolCall, index) => {
              const result = message.tool_results?.[index]
              const isFileEdit = toolCall.name === 'write_file' || toolCall.name === 'edit_file'

              // For file edits, show a simple indicator
              if (isFileEdit && result) {
                const filePath = isFileEditInput(toolCall.input) ? String(toolCall.input.path) : 'file'
                return (
                  <div
                    key={toolCall.id}
                    className="rounded-lg border border-border bg-muted/30 px-3 py-2 text-sm"
                  >
                    <span className="text-muted-foreground">Edited:</span>{' '}
                    <span className="font-mono">{filePath}</span>
                    {result.success ? (
                      <span className="ml-2 text-green-400">✓</span>
                    ) : (
                      <span className="ml-2 text-red-400">✗</span>
                    )}
                  </div>
                )
              }

              // For other tools, show a compact status
              return (
                <div
                  key={toolCall.id}
                  className="rounded-lg border border-border bg-muted/30 px-3 py-2 text-sm flex items-center gap-2"
                >
                  <span className="font-mono">{toolCall.name}</span>
                  {result?.success ? (
                    <span className="text-green-400">✓</span>
                  ) : result ? (
                    <span className="text-red-400">✗</span>
                  ) : (
                    <span className="text-yellow-400">⏳</span>
                  )}
                </div>
              )
            })}
          </div>
        )}
      </div>
    </div>
  )
}, arePropsEqual)

/**
 * Custom comparison function for MessageItem memoization.
 * Only re-render if message content, streaming state, or children change.
 */
function arePropsEqual(prevProps: MessageItemProps, nextProps: MessageItemProps): boolean {
  // Check streaming state
  if (prevProps.isStreaming !== nextProps.isStreaming) {
    return false
  }

  // Check message identity and content
  const prevMessage = prevProps.message
  const nextMessage = nextProps.message

  if (
    prevMessage.id !== nextMessage.id ||
    prevMessage.content !== nextMessage.content ||
    prevMessage.role !== nextMessage.role
  ) {
    return false
  }

  // Check children reference
  if (prevProps.children !== nextProps.children) {
    return false
  }

  // Check tool calls (for legacy support)
  const prevToolCalls = prevMessage.tool_calls
  const nextToolCalls = nextMessage.tool_calls

  if (prevToolCalls?.length !== nextToolCalls?.length) {
    return false
  }

  // All checks passed, props are equal
  return true
}
