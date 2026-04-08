import { useState, useCallback } from 'react'
import { AITimeline } from './AITimeline'
import { MessageInput } from './MessageInput'
import { TerminalOutput } from '../terminal/TerminalOutput'
import { useChat } from '../../hooks/useChat'
import { useSessionStore } from '../../stores/sessionStore'
import { useSettingsStore } from '../../stores/settingsStore'
import { setConfig } from '../../services/ipc/config'
import {
  resolveReference,
  formatReferencesForAI,
  type ResolvedReference,
} from '../../services/referenceResolver'

/**
 * ChatContainer is the main chat interface component.
 * Uses AITimeline for rendering messages and runtime state.
 */
export function ChatContainer() {
  const { activeSessionId, sessions } = useSessionStore()
  const { modelProvider, defaultModel, availableModels, setDefaultModel, setModelProvider } =
    useSettingsStore()
  const conversationId = activeSessionId || 'default'
  const { isStreaming, sendMessage } = useChat(conversationId)
  const [showModelSelector, setShowModelSelector] = useState(false)

  const handleModelChange = useCallback(
    async (modelId: string) => {
      try {
        await setConfig('default_model', modelId)
        setDefaultModel(modelId)
        setShowModelSelector(false)
      } catch {
        // Silently fail
      }
    },
    [setDefaultModel],
  )

  const handleProviderChange = useCallback(
    async (provider: string) => {
      try {
        await setConfig('model_provider', provider)
        setModelProvider(provider)
        setShowModelSelector(false)
      } catch {
        // Silently fail
      }
    },
    [setModelProvider],
  )

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspaceName = activeSession?.workspace_path?.split(/[/\\]/).pop() || ''

  const handleSend = useCallback(
    async (content: string, refs: ResolvedReference[]) => {
      const resolvedRefs: ResolvedReference[] = []
      const wsPath = activeSession?.workspace_path || ''
      for (const ref of refs) {
        if (!ref.content && ref.type === 'file' && wsPath) {
          const resolved = await resolveReference(ref.name, wsPath)
          if (resolved) resolvedRefs.push(resolved)
        } else {
          resolvedRefs.push(ref)
        }
      }
      const refContext = formatReferencesForAI(resolvedRefs)
      sendMessage(refContext + content)
    },
    [activeSession?.workspace_path, sendMessage],
  )

  return (
    <div className="flex h-full flex-col">
      {/* Header with model selector */}
      <div className="flex items-center justify-between border-b border-border px-4 py-2">
        <div className="flex items-center gap-2">
          <span className="text-sm font-medium">AI 对话</span>
          {workspaceName && (
            <span className="text-xs text-muted-foreground">· {workspaceName}</span>
          )}
        </div>

        <div className="relative">
          <button
            className="flex items-center gap-1 rounded-md border border-border px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
            onClick={() => setShowModelSelector(!showModelSelector)}
          >
            <span>{defaultModel || modelProvider || '选择模型'}</span>
            <span className="text-[10px]">▾</span>
          </button>

          {showModelSelector && (
            <div className="absolute right-0 top-full mt-1 min-w-[200px] rounded-md border border-border bg-popover p-1 shadow-lg z-50">
              <div className="px-2 py-1.5 text-xs font-medium text-muted-foreground border-b border-border">
                提供商
              </div>
              <div className="flex gap-1 p-1">
                <button
                  className={`flex-1 rounded px-2 py-1 text-xs transition-colors ${
                    modelProvider === 'anthropic' ? 'bg-primary/20 text-primary' : 'hover:bg-accent'
                  }`}
                  onClick={() => handleProviderChange('anthropic')}
                >
                  Anthropic
                </button>
                <button
                  className={`flex-1 rounded px-2 py-1 text-xs transition-colors ${
                    modelProvider === 'openai' ? 'bg-primary/20 text-primary' : 'hover:bg-accent'
                  }`}
                  onClick={() => handleProviderChange('openai')}
                >
                  OpenAI
                </button>
              </div>

              {availableModels.length > 0 && (
                <>
                  <div className="mt-1 px-2 py-1.5 text-xs font-medium text-muted-foreground border-t border-border">
                    模型
                  </div>
                  {availableModels.map((model) => (
                    <button
                      key={model.id}
                      className={`flex w-full items-center justify-between px-3 py-1.5 text-xs rounded transition-colors ${
                        defaultModel === model.id ? 'bg-primary/10 text-primary' : 'hover:bg-accent'
                      }`}
                      onClick={() => handleModelChange(model.id)}
                    >
                      <span>{model.name}</span>
                      {defaultModel === model.id && <span>✓</span>}
                    </button>
                  ))}
                </>
              )}
            </div>
          )}
        </div>
      </div>

      {/* AI Timeline - uses runtimeStore for state */}
      <div className="flex min-h-0 flex-1 flex-col">
        <AITimeline />
      </div>

      <TerminalOutput />

      {/* Message input */}
      <div className="border-t border-border bg-card">
        <MessageInput onSend={handleSend} disabled={isStreaming} />
      </div>
    </div>
  )
}
