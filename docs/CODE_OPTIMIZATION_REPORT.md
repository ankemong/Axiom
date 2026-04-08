# Axiom 代码优化分析报告

## 概述

本报告针对 Axiom 项目（基于 Tauri 2.0 + React 18 + TypeScript 构建的桌面 AI 编程助手）进行全面的代码优化分析，涵盖性能、可读性、架构、最佳实践和可维护性五个方面。

---

## 一、性能优化

### 1.1 状态更新优化

**问题：runtimeStore 中的频繁状态更新**

`src/stores/runtimeStore.ts:139-149` 中的 `text_delta` 事件处理存在性能问题：

```typescript
// 当前实现 - 每次都创建新数组
case 'text_delta': {
  const messages = [...get().messages]  // 每次复制整个数组
  const lastIndex = messages.length - 1
  if (lastIndex >= 0 && messages[lastIndex].role === 'assistant') {
    messages[lastIndex] = {
      ...messages[lastIndex],
      content: messages[lastIndex].content + event.delta,
    }
  }
  set({ messages })
  break
}
```

**优化建议：**

```typescript
// 方案1: 使用 immer 中间件实现不可变更新
import { create } from 'zustand'
import { immer } from 'zustand/middleware/immer'

export const useRuntimeStore = create<RuntimeState>()(
  immer((set, get) => ({
    // ...
    handleAgentEvent: (event) => {
      switch (event.type) {
        case 'text_delta': {
          set((state) => {
            const lastIndex = state.messages.length - 1
            if (lastIndex >= 0 && state.messages[lastIndex].role === 'assistant') {
              state.messages[lastIndex].content += event.delta
            }
          })
          break
        }
        // ...
      }
    },
  }))
)

// 方案2: 批量更新策略
const contentBuffer = useRef('')
const flushTimeout = useRef<number>()

case 'text_delta': {
  contentBuffer.current += event.delta
  if (!flushTimeout.current) {
    flushTimeout.current = window.setTimeout(() => {
      set((state) => {
        const messages = [...state.messages]
        const lastIndex = messages.length - 1
        if (lastIndex >= 0 && messages[lastIndex].role === 'assistant') {
          messages[lastIndex] = {
            ...messages[lastIndex],
            content: messages[lastIndex].content + contentBuffer.current,
          }
        }
        contentBuffer.current = ''
        flushTimeout.current = undefined
        return { messages }
      })
    }, 16) // ~60fps
  }
  break
}
```

### 1.2 组件渲染优化

**问题：AITimeline 组件不必要的重渲染**

`src/components/chat/AITimeline.tsx` 可以通过以下方式优化：

```typescript
// 当前实现
export function AITimeline() {
  const messages = useRuntimeStore((s) => s.messages)
  const activeToolCalls = useRuntimeStore((s) => s.activeToolCalls)
  // ...

// 优化方案：使用 shallow 比较 + 选择器优化
import { shallow } from 'zustand/shallow'

export function AITimeline() {
  // 使用 selector 避免订阅整个 store
  const lastMessageId = useRuntimeStore(
    useCallback((s) => s.messages[s.messages.length - 1]?.id, [])
  )
  const messageCount = useRuntimeStore((s) => s.messages.length)

  // 派生状态使用 useMemo
  const toolCallsArray = useMemo(
    () => Array.from(activeToolCalls.values()),
    [activeToolCalls.size] // 只依赖 size，而不是整个 Map
  )
```

**优化 MessageItem 组件：**

```typescript
// src/components/chat/MessageItem.tsx
import { memo } from 'react'

interface MessageItemProps {
  message: Message
  isStreaming?: boolean
  children?: ReactNode
}

// 使用 memo 避免不必要的重渲染
export const MessageItem = memo(function MessageItem({
  message,
  isStreaming = false,
  children
}: MessageItemProps) {
  // 组件内容
}, (prevProps, nextProps) => {
  // 自定义比较函数
  return (
    prevProps.message.id === nextProps.message.id &&
    prevProps.message.content === nextProps.message.content &&
    prevProps.isStreaming === nextProps.isStreaming &&
    prevProps.children === nextProps.children
  )
})
```

### 1.3 虚拟列表优化

**问题：消息列表缺少虚拟化**

当消息数量较多时，AITimeline 会渲染大量 DOM 节点：

```typescript
// 当前实现 - 渲染所有消息
{historicalMessages.map((message) => (
  <MessageItem key={message.id} message={message} />
))}

// 优化方案：使用 react-window 或 @tanstack/react-virtual
import { useVirtualizer } from '@tanstack/react-virtual'

export function AITimeline() {
  const parentRef = useRef<HTMLDivElement>(null)
  const messages = useRuntimeStore((s) => s.messages)

  const virtualizer = useVirtualizer({
    count: messages.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 100, // 预估消息高度
    overscan: 5,
  })

  return (
    <div ref={parentRef} className="flex-1 overflow-y-auto">
      <div style={{ height: virtualizer.getTotalSize() }}>
        {virtualizer.getVirtualItems().map((virtualItem) => (
          <div
            key={virtualItem.key}
            style={{
              position: 'absolute',
              transform: `translateY(${virtualItem.start}px)`,
            }}
          >
            <MessageItem message={messages[virtualItem.index]} />
          </div>
        ))}
      </div>
    </div>
  )
}
```

### 1.4 文件树懒加载优化

**问题：WorkspacePanel 文件树展开时加载所有子节点**

`src/components/workspace/WorkspacePanel.tsx:446-467`：

```typescript
// 当前实现
const handleExpand = useCallback(async () => {
  // 每次展开都重新加载
  const entries = await listFiles(node.path, workspacePath)
  // ...
}, [node.path, children, isExpanded, workspacePath])

// 优化方案：添加缓存层
const fileCache = useRef(new Map<string, FileNode[]>())

const handleExpand = useCallback(async () => {
  const cacheKey = `${workspacePath}:${node.path}`

  if (fileCache.current.has(cacheKey)) {
    setChildren(fileCache.current.get(cacheKey)!)
    setIsExpanded(true)
    return
  }

  setIsLoading(true)
  try {
    const entries = await listFiles(node.path, workspacePath)
    const childNodes: FileNode[] = entries.map((entry: FileInfo) => ({
      name: entry.name,
      path: entry.path,
      type: entry.is_directory ? 'directory' : 'file',
      children: entry.is_directory ? [] : undefined,
    }))
    fileCache.current.set(cacheKey, childNodes)
    setChildren(childNodes)
    setIsExpanded(true)
  } finally {
    setIsLoading(false)
  }
}, [node.path, workspacePath])
```

### 1.5 事件监听器清理

**问题：PreviewPanel 中事件监听器未正确清理**

`src/components/mobile_preview/PreviewPanel.tsx:39-66`：

```typescript
// 当前实现 - 异步监听器注册可能导致竞态条件
useEffect(() => {
  const listeners: UnlistenFn[] = []

  onPreviewLog(({ log }) => {
    addLog(log)
  }).then((unlisten) => listeners.push(unlisten))
  // ...
}, [addLog, updateStatus, setQrCode, clearSession])

// 优化方案：使用 AbortController 和同步注册
useEffect(() => {
  const abortController = new AbortController()
  let listeners: UnlistenFn[] = []

  const setupListeners = async () => {
    if (abortController.signal.aborted) return

    const unlisten1 = await onPreviewLog(({ log }) => {
      if (!abortController.signal.aborted) addLog(log)
    })
    listeners.push(unlisten1)

    // ... 其他监听器
  }

  setupListeners()

  return () => {
    abortController.abort()
    listeners.forEach((fn) => fn())
    listeners = []
  }
}, [addLog, updateStatus, setQrCode, clearSession])
```

---

## 二、代码可读性优化

### 2.1 常量和魔法数字

**问题：WorkspacePanel 中存在硬编码值**

```typescript
// src/components/workspace/WorkspacePanel.tsx
// 当前实现 - 硬编码字符串
<span>📄</span> 新建文件
<span>📁</span> 新建文件夹
initialName: isDirectory ? '新文件夹' : '新文件'

// 优化方案：提取常量
// src/lib/constants.ts
export const FILE_TREE = {
  NEW_FILE_LABEL: '新建文件',
  NEW_FOLDER_LABEL: '新文件夹',
  FILE_ICON: '📄',
  FOLDER_ICON: '📁',
} as const

// 使用时
<span>{FILE_TREE.FILE_ICON}</span> {FILE_TREE.NEW_FILE_LABEL}
```

### 2.2 组件拆分

**问题：WorkspacePanel 组件过于庞大（520+ 行）**

```typescript
// 当前结构 - 所有逻辑在一个文件
// src/components/workspace/WorkspacePanel.tsx

// 优化方案：拆分为多个子组件
// src/components/workspace/WorkspacePanel.tsx
export function WorkspacePanel() {
  // 只保留核心逻辑
}

// src/components/workspace/FileTree.tsx
export function FileTree({ nodes, onSelect, onContextMenu }: FileTreeProps) {
  // 文件树渲染逻辑
}

// src/components/workspace/ContextMenu.tsx
export function FileContextMenu({ menu, onClose }: ContextMenuProps) {
  // 右键菜单逻辑
}

// src/components/workspace/FileDialogs.tsx
export function RenameDialog({ ... }: RenameDialogProps) { }
export function CreateFileDialog({ ... }: CreateFileDialogProps) { }

// src/hooks/useFileTree.ts
export function useFileTree(workspacePath: string) {
  // 文件树状态和操作逻辑
}
```

### 2.3 函数命名和注释

**问题：部分函数缺少清晰的命名和文档**

```typescript
// 当前实现 - useChat.ts
const loadHistory = useCallback(async () => {
  // ...
}, [conversationId, setMessages, setLoading, clearToolCalls, clearPatches, setError])

// 优化方案：添加 JSDoc
/**
 * Loads the message history for the current conversation.
 *
 * Clears previous session state before loading to prevent stale data.
 * This includes clearing tool calls, patches, and any existing errors.
 *
 * @throws {Error} If the conversation ID is invalid or messages fail to load
 * @example
 * // Called automatically when conversationId changes
 * useEffect(() => {
 *   loadHistory()
 * }, [loadHistory])
 */
const loadHistory = useCallback(async () => {
  // ...
}, [conversationId, setMessages, setLoading, clearToolCalls, clearPatches, setError])
```

### 2.4 类型定义优化

**问题：ipc.ts 中重复的类型守卫函数**

```typescript
// src/types/ipc.ts - 当前实现
export function isTextDeltaEvent(event: AgentEvent): event is AgentEvent & { type: 'text_delta' } {
  return event.type === 'text_delta'
}
export function isToolUseEvent(event: AgentEvent): event is AgentEvent & { type: 'tool_use' } {
  return event.type === 'tool_use'
}
// ... 多个类似函数

// 优化方案：使用泛型工厂函数
type AgentEventType = AgentEvent['type']

function createEventGuard<T extends AgentEventType>(type: T) {
  return (event: AgentEvent): event is Extract<AgentEvent, { type: T }> =>
    event.type === type
}

export const isTextDeltaEvent = createEventGuard('text_delta')
export const isToolUseEvent = createEventGuard('tool_use')
export const isToolResultEvent = createEventGuard('tool_result')
export const isTurnCompleteEvent = createEventGuard('turn_complete')
export const isErrorEvent = createEventGuard('error')
export const isUsageUpdateEvent = createEventGuard('usage_update')
export const isDiagnosticEvent = createEventGuard('diagnostic')
```

### 2.5 条件渲染优化

**问题：PreviewPanel 中复杂的条件渲染**

```typescript
// src/components/mobile_preview/PreviewPanel.tsx:188-228
// 当前实现 - 嵌套三元表达式
<PhoneFrame className="border-gray-700">
  {session?.status.state === 'ready' && session.status.preview_url ? (
    <iframe ... />
  ) : (
    <div>
      {session?.status.state === 'starting' && (...)}
      {session?.status.state === 'building' && (...)}
      {session?.status.state === 'error' && (...)}
      {!session && (...)}
    </div>
  )}
</PhoneFrame>

// 优化方案：使用状态模式或组件映射
const PREVIEW_STATES = {
  ready: ReadyPreview,
  starting: LoadingPreview,
  building: BuildingPreview,
  error: ErrorPreview,
  idle: EmptyPreview,
} as const

function PreviewContent({ session }: { session: PreviewSession | null }) {
  const state = session?.status.state ?? 'idle'
  const Component = PREVIEW_STATES[state]

  return <Component session={session} />
}
```

---

## 三、架构合理性优化

### 3.1 Store 职责拆分

**问题：runtimeStore 职责过重**

当前 `runtimeStore` 管理 7 种不同的状态域，违反单一职责原则：

```typescript
// 当前结构
interface RuntimeState {
  messages: Message[]
  activeToolCalls: Map<string, ToolCallInfo>
  pendingPatches: Map<string, PatchInfo>
  usage: UsageInfo | null
  previewStatus: PreviewStatus
  diagnostics: DiagnosticInfo[]
  mcpServerStates: Map<string, { name: string; state: string }>
}
```

**优化方案：按领域拆分 Store**

```
src/stores/
├── conversation/
│   ├── messageStore.ts      # 消息管理
│   ├── toolCallStore.ts     # 工具调用状态
│   └── patchStore.ts        # 补丁提案状态
├── preview/
│   └── previewStore.ts      # 预览状态（已存在，整合）
├── diagnostics/
│   └── diagnosticStore.ts   # 诊断信息
├── mcp/
│   └── mcpStore.ts          # MCP 服务器状态
└── telemetry/
    └── usageStore.ts        # 使用统计
```

```typescript
// src/stores/conversation/messageStore.ts
import { create } from 'zustand'

interface MessageState {
  messages: Message[]
  isStreaming: boolean
  currentTurnId: string | null
  error: string | null

  setMessages: (messages: Message[]) => void
  addMessage: (message: Message) => void
  appendToLastMessage: (delta: string) => void
  clearMessages: () => void
}

export const useMessageStore = create<MessageState>((set, get) => ({
  messages: [],
  isStreaming: false,
  currentTurnId: null,
  error: null,

  // ...
}))

// src/stores/conversation/toolCallStore.ts
interface ToolCallState {
  activeToolCalls: Map<string, ToolCallInfo>

  addToolCall: (id: string, name: string, input: unknown) => void
  updateToolResult: (id: string, output: string, success: boolean) => void
  clearToolCalls: () => void
}

export const useToolCallStore = create<ToolCallState>((set) => ({
  activeToolCalls: new Map(),
  // ...
}))
```

### 3.2 Hooks 和 Store 重复

**问题：useWorkspace 与 workspaceStore 功能重叠**

```typescript
// src/hooks/useWorkspace.ts
export function useWorkspace() {
  const [workspace, setWorkspace] = useState<Workspace | null>(null)
  // ...
}

// src/stores/workspaceStore.ts
export const useWorkspaceStore = create<WorkspaceState>((set) => ({
  workspace: null,
  // ...
}))
```

**优化方案：统一使用 Store**

```typescript
// 删除 useWorkspace.ts，统一使用 workspaceStore
// 或保留 hook 作为 Store 的封装

// src/hooks/useWorkspace.ts
import { useWorkspaceStore } from '../stores/workspaceStore'

export function useWorkspace() {
  const { workspace, setWorkspace, clearWorkspace } = useWorkspaceStore()

  const openWorkspace = useCallback((path: string) => {
    setWorkspace({
      path,
      name: path.split('/').pop() || path,
      is_open: true
    })
  }, [setWorkspace])

  const closeWorkspace = useCallback(() => {
    clearWorkspace()
  }, [clearWorkspace])

  return {
    workspace,
    openWorkspace,
    closeWorkspace,
  }
}
```

### 3.3 服务层抽象

**问题：IPC 服务缺少统一的错误处理**

```typescript
// 当前实现 - 每个 IPC 调用独立处理错误
// src/services/ipc/agent.ts
export async function sendAgentMessage(...) {
  return invoke<void>('send_agent_message', { conversationId, messages })
  // 无统一错误处理
}

// src/services/ipc/file.ts
export async function listFiles(...) {
  return invoke<FileInfo[]>(...)
  // 无统一错误处理
}
```

**优化方案：创建统一的 IPC 封装层**

```typescript
// src/services/ipc/base.ts
import { invoke } from '@tauri-apps/api/core'

export interface IpcError {
  code: string
  message: string
  details?: unknown
}

export class IpcClient {
  private static async call<T>(
    command: string,
    args: Record<string, unknown>
  ): Promise<T> {
    try {
      return await invoke<T>(command, args)
    } catch (error) {
      const ipcError: IpcError = {
        code: 'UNKNOWN_ERROR',
        message: error instanceof Error ? error.message : String(error),
      }

      // 解析 Tauri 错误
      if (typeof error === 'object' && error !== null) {
        const err = error as Record<string, unknown>
        if (err.code) ipcError.code = String(err.code)
        if (err.message) ipcError.message = String(err.message)
      }

      throw ipcError
    }
  }

  static get = <T>(command: string, args: Record<string, unknown> = {}) =>
    this.call<T>(command, args)
}

// src/services/ipc/agent.ts
import { IpcClient } from './base'

export async function sendAgentMessage(
  conversationId: string,
  messages: Array<{ role: string; content: string }>
): Promise<void> {
  return IpcClient.get('send_agent_message', { conversationId, messages })
}
```

### 3.4 Context 使用优化

**问题：contexts 目录只有单一文件**

当前只有 `PreviewContext.tsx`，但 `PreviewStore` 已经管理了状态。

**优化方案：评估 Context 的必要性**

```typescript
// 如果 PreviewContext 提供的是派生状态或组合逻辑，保留它
// src/contexts/PreviewContext.tsx
import { createContext, useContext, useMemo } from 'react'
import { usePreviewStore } from '../stores/previewStore'
import { useRuntimeStore } from '../stores/runtimeStore'

interface PreviewContextValue {
  // 组合多个 store 的派生状态
  isActive: boolean
  canStart: boolean
  errorDetails: string | null
}

const PreviewContext = createContext<PreviewContextValue | null>(null)

export function PreviewProvider({ children }: { children: React.ReactNode }) {
  const preview = usePreviewStore()
  const runtime = useRuntimeStore()

  const value = useMemo<PreviewContextValue>(() => ({
    isActive: preview.session !== null,
    canStart: !preview.isLoading && !preview.session,
    errorDetails: preview.error ?? runtime.diagnostics.find(d => d.category === 'preview')?.message ?? null,
  }), [preview, runtime])

  return (
    <PreviewContext.Provider value={value}>
      {children}
    </PreviewContext.Provider>
  )
}

export const usePreviewContext = () => {
  const context = useContext(PreviewContext)
  if (!context) throw new Error('usePreviewContext must be used within PreviewProvider')
  return context
}
```

---

## 四、最佳实践优化

### 4.1 React 最佳实践

**问题：useEffect 依赖项不完整**

```typescript
// src/hooks/useChat.ts:72-123
useEffect(() => {
  const setupListener = async () => {
    unlistenRef.current = await listenToAgentEvents((payload: AgentEventPayload) => {
      // ...
      if (event.type === 'turn_complete') {
        // ...
        saveMessage(conversationId, 'assistant', assistantContentRef.current).catch(...)
        // conversationId 在闭包中，但不在依赖数组
      }
    })
  }
  // ...
}, [conversationId, handleAgentEvent, clearToolCalls, clearPatches])
// saveMessage 可能应该是依赖项
```

**优化方案：**

```typescript
useEffect(() => {
  let mounted = true
  let unlisten: (() => void) | null = null

  const setupListener = async () => {
    unlisten = await listenToAgentEvents((payload: AgentEventPayload) => {
      if (!mounted) return
      if (payload.conversation_id !== conversationId) return

      const event = extractEvent(payload)

      if (event.type === 'text_delta') {
        assistantContentRef.current += event.delta
      }

      handleAgentEvent(event)

      if (event.type === 'turn_complete') {
        if (currentAssistantIdRef.current && assistantContentRef.current) {
          saveMessage(conversationId, 'assistant', assistantContentRef.current)
            .catch(console.error)
        }
        resetStreamingState()
      }
    })
  }

  setupListener()

  return () => {
    mounted = false
    unlisten?.()
  }
}, [conversationId, handleAgentEvent]) // 依赖项精简

const resetStreamingState = useCallback(() => {
  currentAssistantIdRef.current = null
  assistantContentRef.current = ''
  clearToolCalls()
}, [clearToolCalls])
```

### 4.2 TypeScript 最佳实践

**问题：any 类型使用**

```typescript
// src/stores/runtimeStore.ts
export interface ToolCallInfo {
  id: string
  name: string
  input: any  // 应该使用更严格的类型
  output?: string
  success?: boolean
  status: 'pending' | 'running' | 'completed' | 'failed'
}

// src/components/chat/MessageItem.tsx
const result = message.tool_results?.[index]
const isFileEdit = toolCall.name === 'write_file' || toolCall.name === 'edit_file'
// ...
{(toolCall.input as any)?.path || 'file'}  // 类型断言不安全
```

**优化方案：**

```typescript
// src/types/tool.ts
export interface ToolInputMap {
  write_file: { path: string; content: string }
  edit_file: { path: string; old_text: string; new_text: string }
  read_file: { path: string }
  execute_command: { command: string; args?: string[] }
  // ... 其他工具
}

export type ToolName = keyof ToolInputMap

export interface ToolCallInfo<T extends ToolName = ToolName> {
  id: string
  name: T
  input: ToolInputMap[T]
  output?: string
  success?: boolean
  status: 'pending' | 'running' | 'completed' | 'failed'
}

// 使用类型守卫
function isFileEditTool(name: string): name is 'write_file' | 'edit_file' {
  return name === 'write_file' || name === 'edit_file'
}

// MessageItem.tsx
{isFileEditTool(toolCall.name) && (
  <span className="font-mono">{toolCall.input.path}</span>
)}
```

### 4.3 Tauri 最佳实践

**问题：缺少命令取消支持**

```typescript
// 当前实现 - 无法取消长时间运行的命令
export async function sendAgentMessage(
  conversationId: string,
  messages: Array<{ role: string; content: string }>
): Promise<void> {
  return invoke<void>('send_agent_message', { conversationId, messages })
}
```

**优化方案：**

```typescript
// src/services/ipc/agent.ts
export interface AgentMessageOptions {
  signal?: AbortSignal
}

export async function sendAgentMessage(
  conversationId: string,
  messages: Array<{ role: string; content: string }>,
  options?: AgentMessageOptions
): Promise<void> {
  const { signal } = options ?? {}

  // 检查是否已取消
  signal?.throwIfAborted()

  const promise = invoke<void>('send_agent_message', {
    conversationId,
    messages,
  })

  // 支持 AbortController
  if (signal) {
    return Promise.race([
      promise,
      new Promise<never>((_, reject) => {
        signal.addEventListener('abort', () => {
          cancelAgentTurn(conversationId).catch(console.error)
          reject(new DOMException('Aborted', 'AbortError'))
        })
      }),
    ])
  }

  return promise
}
```

### 4.4 错误边界

**问题：缺少错误边界组件**

```typescript
// 新建文件: src/components/ErrorBoundary.tsx
import { Component, ErrorInfo, ReactNode } from 'react'

interface Props {
  children: ReactNode
  fallback?: ReactNode
  onError?: (error: Error, errorInfo: ErrorInfo) => void
}

interface State {
  hasError: boolean
  error: Error | null
}

export class ErrorBoundary extends Component<Props, State> {
  constructor(props: Props) {
    super(props)
    this.state = { hasError: false, error: null }
  }

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error }
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error('Error caught by boundary:', error, errorInfo)
    this.props.onError?.(error, errorInfo)
  }

  render() {
    if (this.state.hasError) {
      return this.props.fallback ?? (
        <div className="flex h-full items-center justify-center p-4">
          <div className="text-center">
            <h2 className="text-lg font-semibold text-red-400">Something went wrong</h2>
            <p className="mt-2 text-sm text-muted-foreground">
              {this.state.error?.message}
            </p>
            <button
              className="mt-4 rounded bg-primary px-4 py-2 text-sm text-white"
              onClick={() => this.setState({ hasError: false, error: null })}
            >
              Try again
            </button>
          </div>
        </div>
      )
    }

    return this.props.children
  }
}

// 使用方式
// src/App.tsx
import { ErrorBoundary } from './components/ErrorBoundary'

function App() {
  return (
    <ErrorBoundary>
      <MainLayout />
    </ErrorBoundary>
  )
}
```

---

## 五、可维护性优化

### 5.1 目录结构优化

**建议的目录结构重组：**

```
src/
├── app/                          # 应用级配置
│   ├── App.tsx
│   ├── main.tsx
│   └── providers/
│       └── PreviewProvider.tsx
│
├── features/                     # 按功能模块组织
│   ├── chat/
│   │   ├── components/
│   │   │   ├── AITimeline.tsx
│   │   │   ├── MessageItem.tsx
│   │   │   └── ...
│   │   ├── hooks/
│   │   │   └── useChat.ts
│   │   ├── stores/
│   │   │   ├── messageStore.ts
│   │   │   └── toolCallStore.ts
│   │   └── types.ts
│   │
│   ├── workspace/
│   │   ├── components/
│   │   │   ├── WorkspacePanel.tsx
│   │   │   ├── FileTree.tsx
│   │   │   └── ...
│   │   ├── hooks/
│   │   │   └── useFileTree.ts
│   │   └── stores/
│   │       └── workspaceStore.ts
│   │
│   ├── editor/
│   ├── settings/
│   ├── preview/
│   └── terminal/
│
├── shared/                       # 共享模块
│   ├── components/
│   │   ├── ui/
│   │   ├── ErrorBoundary.tsx
│   │   └── LoadingSpinner.tsx
│   ├── hooks/
│   ├── lib/
│   │   ├── utils.ts
│   │   └── constants.ts
│   └── types/
│
└── services/                     # 服务层保持独立
    ├── ipc/
    ├── api/
    └── storage/
```

### 5.2 测试文件组织

**问题：缺少测试文件**

建议为关键模块添加测试：

```typescript
// src/stores/__tests__/runtimeStore.test.ts
import { describe, it, expect, beforeEach } from 'vitest'
import { useRuntimeStore } from '../runtimeStore'

describe('runtimeStore', () => {
  beforeEach(() => {
    useRuntimeStore.getState().reset()
  })

  it('should handle text_delta events', () => {
    const store = useRuntimeStore.getState()

    // 添加初始消息
    store.addMessage({
      id: '1',
      role: 'assistant',
      content: '',
      created_at: new Date().toISOString(),
    })

    // 处理 text_delta 事件
    store.handleAgentEvent({ type: 'text_delta', delta: 'Hello' })

    expect(store.messages[0].content).toBe('Hello')
  })

  it('should track tool calls', () => {
    const store = useRuntimeStore.getState()

    store.handleAgentEvent({
      type: 'tool_use',
      id: 'tool-1',
      name: 'read_file',
      input: { path: '/test.ts' },
    })

    expect(store.activeToolCalls.has('tool-1')).toBe(true)
    expect(store.activeToolCalls.get('tool-1')?.status).toBe('running')
  })
})
```

### 5.3 日志和监控

**问题：缺少统一的日志系统**

```typescript
// 新建文件: src/lib/logger.ts
type LogLevel = 'debug' | 'info' | 'warn' | 'error'

interface Logger {
  debug: (message: string, data?: unknown) => void
  info: (message: string, data?: unknown) => void
  warn: (message: string, data?: unknown) => void
  error: (message: string, error?: Error) => void
}

const LOG_LEVELS: Record<LogLevel, number> = {
  debug: 0,
  info: 1,
  warn: 2,
  error: 3,
}

class AppLogger implements Logger {
  private minLevel: LogLevel = import.meta.env.DEV ? 'debug' : 'info'

  private log(level: LogLevel, message: string, data?: unknown) {
    if (LOG_LEVELS[level] < LOG_LEVELS[this.minLevel]) return

    const timestamp = new Date().toISOString()
    const prefix = `[${timestamp}] [${level.toUpperCase()}]`

    switch (level) {
      case 'debug':
        console.debug(prefix, message, data ?? '')
        break
      case 'info':
        console.info(prefix, message, data ?? '')
        break
      case 'warn':
        console.warn(prefix, message, data ?? '')
        break
      case 'error':
        console.error(prefix, message, data ?? '')
        break
    }
  }

  debug(message: string, data?: unknown) { this.log('debug', message, data) }
  info(message: string, data?: unknown) { this.log('info', message, data) }
  warn(message: string, data?: unknown) { this.log('warn', message, data) }
  error(message: string, error?: Error) {
    this.log('error', message, error)
    // 可选：发送到错误追踪服务
  }
}

export const logger = new AppLogger()

// 使用方式
import { logger } from '../lib/logger'

logger.debug('Loading messages', { conversationId })
logger.error('Failed to send message', err)
```

### 5.4 配置管理

**问题：环境配置分散**

```typescript
// 新建文件: src/lib/config.ts
interface AppConfig {
  isDev: boolean
  api: {
    timeout: number
    retryAttempts: number
  }
  ui: {
    maxMessagesPerPage: number
    debounceMs: number
  }
  preview: {
    defaultPort: number
    logLimit: number
  }
}

export const config: AppConfig = {
  isDev: import.meta.env.DEV,

  api: {
    timeout: 30000,
    retryAttempts: 3,
  },

  ui: {
    maxMessagesPerPage: 50,
    debounceMs: 16, // ~60fps
  },

  preview: {
    defaultPort: 19000,
    logLimit: 500,
  },
}

// 使用方式
import { config } from '../lib/config'

const logs = [...state.previewStatus.logs, log].slice(-config.preview.logLimit)
```

---

## 六、Mobile Preview 特殊优化

### 6.1 QR 码生成优化

```typescript
// 当前实现 - 每次都重新生成
// src/components/mobile_preview/PreviewPanel.tsx:48
generatePreviewQr(url).then(setQrCode).catch(console.error)

// 优化方案：缓存 QR 码
const qrCache = useRef(new Map<string, string>())

const generateCachedQr = useCallback(async (url: string) => {
  if (qrCache.current.has(url)) {
    setQrCode(qrCache.current.get(url)!)
    return
  }

  try {
    const qr = await generatePreviewQr(url)
    qrCache.current.set(url, qr)
    setQrCode(qr)
  } catch (error) {
    console.error('Failed to generate QR code:', error)
  }
}, [setQrCode])
```

### 6.2 日志虚拟化

```typescript
// PreviewLogPanel 大量日志时的性能问题
// 使用虚拟列表优化
import { useVirtualizer } from '@tanstack/react-virtual'

export function PreviewLogPanel({ logs, isVisible }: PreviewLogPanelProps) {
  const parentRef = useRef<HTMLDivElement>(null)

  const virtualizer = useVirtualizer({
    count: logs.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 20,
    overscan: 10,
  })

  if (!isVisible) return null

  return (
    <div ref={parentRef} className="h-48 overflow-y-auto">
      <div style={{ height: virtualizer.getTotalSize() }}>
        {virtualizer.getVirtualItems().map((item) => (
          <div
            key={item.key}
            style={{ position: 'absolute', top: item.start, width: '100%' }}
            className="px-2 py-0.5 text-xs font-mono"
          >
            {logs[item.index]}
          </div>
        ))}
      </div>
    </div>
  )
}
```

---

## 七、优先级建议

### 高优先级（立即实施）
1. **性能优化**：text_delta 批量更新、MessageItem memo 化
2. **错误处理**：添加 ErrorBoundary、统一 IPC 错误处理
3. **类型安全**：修复 any 类型、完善类型定义

### 中优先级（近期实施）
4. **架构优化**：runtimeStore 拆分、服务层抽象
5. **组件拆分**：WorkspacePanel 模块化
6. **日志系统**：统一日志管理

### 低优先级（长期改进）
7. **目录重组**：按功能模块重新组织
8. **虚拟列表**：消息列表和日志列表虚拟化
9. **测试覆盖**：添加单元测试和集成测试

---

## 总结

Axiom 项目整体架构清晰，代码质量较高。主要优化方向集中在：

1. **性能**：减少不必要的重渲染，优化状态更新策略
2. **类型安全**：消除 any 类型，完善类型定义
3. **模块化**：拆分大型组件和 store，提高可维护性
4. **错误处理**：添加统一错误处理和边界保护
5. **工程化**：完善日志、配置和测试体系

建议按照优先级逐步实施优化，每次改进后进行性能测试和回归验证。
