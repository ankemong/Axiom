// Axiom - OpenCode Style Replica
// 复刻 OpenCode 界面风格

import { StrictMode, useState, useEffect, createContext, useContext, useCallback } from 'react'
import { createRoot } from 'react-dom/client'
import { cn } from '@/lib/utils'

// 路由上下文
const RouteContext = createContext<{
  pathname: string
  searchParams: URLSearchParams
}>({
  pathname: '/app',
  searchParams: new URLSearchParams(),
})

// 简化的 useRouter
function useRouter() {
  const navigate = useCallback((path: string) => {
    window.history.pushState({}, '', path)
    window.dispatchEvent(new PopStateEvent('popstate'))
  }, [])
  return { push: navigate, replace: navigate, back: () => window.history.back() }
}

// 简化的 useSearchParams
function useSearchParams() {
  const [params, setParams] = useState(() => new URLSearchParams(window.location.search))
  useEffect(() => {
    const handler = () => setParams(new URLSearchParams(window.location.search))
    window.addEventListener('popstate', handler)
    return () => window.removeEventListener('popstate', handler)
  }, [])
  return params
}

// 路由组件
function Router({ children }: { children: React.ReactNode }) {
  const [route, setRoute] = useState(() => {
    const path = window.location.pathname || '/app'
    return { pathname: path, searchParams: new URLSearchParams(window.location.search) }
  })

  useEffect(() => {
    const handler = () => {
      setRoute({
        pathname: window.location.pathname || '/app',
        searchParams: new URLSearchParams(window.location.search),
      })
    }
    window.addEventListener('popstate', handler)
    return () => window.removeEventListener('popstate', handler)
  }, [])

  return <RouteContext.Provider value={route}>{children}</RouteContext.Provider>
}

// ============ 页面组件 ============

function ChatPage() {
  const [messages, setMessages] = useState<
    Array<{ id: string; role: 'user' | 'assistant'; content: string; timestamp?: string }>
  >([])
  const [input, setInput] = useState('')
  const [isLoading, setIsLoading] = useState(false)
  const router = useRouter()
  const searchParams = useSearchParams()

  useEffect(() => {
    const firstMessage = searchParams.get('firstMessage')
    if (firstMessage) {
      setInput(firstMessage)
    }
  }, [searchParams])

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!input.trim() || isLoading) return

    const userMessage = {
      id: Date.now().toString(),
      role: 'user' as const,
      content: input,
      timestamp: new Date().toLocaleTimeString(),
    }
    setMessages((prev) => [...prev, userMessage])
    setInput('')
    setIsLoading(true)

    // TODO: 连接 Tauri 后端 API
    setTimeout(() => {
      setMessages((prev) => [
        ...prev,
        {
          id: (Date.now() + 1).toString(),
          role: 'assistant',
          content: `收到消息: "${userMessage.content}"\n\nAxiom AI 助手正在待命...`,
          timestamp: new Date().toLocaleTimeString(),
        },
      ])
      setIsLoading(false)
    }, 1000)
  }

  return (
    <div className="flex flex-col h-full">
      {/* 消息列表 */}
      <div className="flex-1 overflow-y-auto p-4 space-y-3">
        {messages.length === 0 ? (
          <div className="flex items-center justify-center h-full">
            <div className="text-center">
              <div className="text-3xl mb-3">🤖</div>
              <h2 className="text-lg font-medium text-foreground mb-1">Axiom AI Assistant</h2>
              <p className="text-sm text-muted-foreground">开始新对话</p>
            </div>
          </div>
        ) : (
          messages.map((msg) => (
            <div
              key={msg.id}
              className={cn('flex', msg.role === 'user' ? 'justify-end' : 'justify-start')}
            >
              <div
                className={cn(
                  'max-w-[80%] rounded-lg px-4 py-2.5 text-sm',
                  msg.role === 'user'
                    ? 'bg-foreground text-background'
                    : 'bg-muted text-foreground',
                )}
              >
                <div className="whitespace-pre-wrap">{msg.content}</div>
                {msg.timestamp && <div className="text-xs opacity-50 mt-1">{msg.timestamp}</div>}
              </div>
            </div>
          ))
        )}
        {isLoading && (
          <div className="flex justify-start">
            <div className="bg-muted rounded-lg px-4 py-2.5">
              <div className="flex items-center gap-2 text-sm text-muted-foreground">
                <span className="animate-pulse">●</span>
                <span>思考中...</span>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* 输入框 */}
      <form onSubmit={handleSubmit} className="border-t border-border p-4">
        <div className="flex gap-2 items-center">
          <input
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            placeholder="输入消息..."
            className="flex-1 rounded-lg border border-border bg-background px-4 py-2.5 text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-foreground/20"
          />
          <button
            type="submit"
            disabled={!input.trim() || isLoading}
            className="inline-flex items-center justify-center rounded-lg bg-foreground px-4 py-2.5 text-sm font-medium text-background hover:opacity-90 disabled:opacity-50 transition-opacity"
          >
            发送
          </button>
        </div>
      </form>
    </div>
  )
}

function SettingsPage() {
  const router = useRouter()

  return (
    <div className="p-6 max-w-2xl mx-auto">
      <h1 className="text-xl font-semibold mb-6 text-foreground">设置</h1>

      <div className="space-y-4">
        {/* 常规设置 */}
        <div className="rounded-lg border border-border bg-card">
          <div className="px-4 py-3 border-b border-border">
            <h2 className="text-sm font-medium text-foreground">常规</h2>
          </div>
          <div className="p-4 space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-foreground">深色模式</p>
                <p className="text-xs text-muted-foreground mt-0.5">切换主题</p>
              </div>
              <select className="rounded border border-border bg-background px-3 py-1.5 text-sm text-foreground">
                <option value="dark">深色</option>
                <option value="light">浅色</option>
                <option value="system">跟随系统</option>
              </select>
            </div>
          </div>
        </div>

        {/* AI 设置 */}
        <div className="rounded-lg border border-border bg-card">
          <div className="px-4 py-3 border-b border-border">
            <h2 className="text-sm font-medium text-foreground">AI 模型</h2>
          </div>
          <div className="p-4 space-y-4">
            <div>
              <label className="text-sm font-medium text-foreground">默认模型</label>
              <select className="mt-1.5 w-full rounded border border-border bg-background px-3 py-2 text-sm text-foreground">
                <option value="claude-sonnet-4-20250514">Claude Sonnet 4</option>
                <option value="gpt-4">GPT-4</option>
                <option value="gpt-3.5">GPT-3.5</option>
              </select>
            </div>
          </div>
        </div>

        {/* 关于 */}
        <div className="rounded-lg border border-border bg-card">
          <div className="px-4 py-3 border-b border-border">
            <h2 className="text-sm font-medium text-foreground">关于</h2>
          </div>
          <div className="p-4">
            <p className="text-sm text-muted-foreground">
              Axiom Desktop
              <br />
              本地优先的桌面 AI 编程助手
            </p>
          </div>
        </div>
      </div>
    </div>
  )
}

function PreviewPage() {
  const router = useRouter()

  return (
    <div className="p-6">
      <h1 className="text-xl font-semibold mb-6 text-foreground">文件预览</h1>
      <div className="rounded-lg border border-border bg-card p-8 text-center">
        <p className="text-muted-foreground">选择一个文件来预览</p>
      </div>
    </div>
  )
}

// ============ 主应用组件 ============

function AxiomApp() {
  const [pathname, setPathname] = useState(window.location.pathname || '/app')
  const [menuOpen, setMenuOpen] = useState(false)

  useEffect(() => {
    const handler = () => setPathname(window.location.pathname || '/app')
    window.addEventListener('popstate', handler)
    return () => window.removeEventListener('popstate', handler)
  }, [])

  // 导航项
  const navItems = [
    { path: '/app', label: '对话', icon: '💬' },
    { path: '/app/settings', label: '设置', icon: '⚙️' },
    { path: '/craft', label: '预览', icon: '📄' },
  ]

  // 模拟最近项目
  const recentProjects = [
    { path: 'E:\\Axiom', time: '1小时前' },
    { path: 'E:\\Deyra', time: '11天前' },
  ]

  // 渲染当前页面
  const renderPage = () => {
    if (pathname === '/app' || pathname === '/') return <ChatPage />
    if (pathname === '/app/settings') return <SettingsPage />
    if (pathname === '/craft') return <PreviewPage />
    return <ChatPage />
  }

  return (
    <Router>
      <div className="min-h-screen bg-background text-foreground flex">
        {/* 左侧边栏 */}
        <aside className="w-64 border-r border-border flex flex-col bg-card/50">
          {/* 边栏头部 */}
          <div className="h-12 flex items-center px-3 border-b border-border">
            <button
              onClick={() => setMenuOpen(!menuOpen)}
              className="p-2 rounded hover:bg-muted transition-colors"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M4 6h16M4 12h16M4 18h16"
                />
              </svg>
            </button>
          </div>

          {/* 导航区域 */}
          <div className="flex-1 overflow-y-auto">
            <div className="p-3">
              <div className="text-xs font-medium text-muted-foreground mb-2 px-2">项目和会话</div>

              <nav className="space-y-0.5">
                {navItems.map((item) => (
                  <button
                    key={item.path}
                    onClick={() => window.history.pushState({}, '', item.path)}
                    className={cn(
                      'w-full flex items-center gap-2 rounded-md px-3 py-2 text-sm transition-colors',
                      pathname === item.path
                        ? 'bg-foreground text-background font-medium'
                        : 'text-foreground hover:bg-muted',
                    )}
                  >
                    <span>{item.icon}</span>
                    <span>{item.label}</span>
                  </button>
                ))}
              </nav>
            </div>

            {/* 最近项目 */}
            <div className="p-3 pt-0">
              <div className="text-xs font-medium text-muted-foreground mb-2 px-2 mt-4">
                最近项目
              </div>
              <div className="space-y-0.5">
                {recentProjects.map((project, i) => (
                  <button
                    key={i}
                    className="w-full flex items-center justify-between rounded-md px-3 py-2 text-sm text-foreground hover:bg-muted transition-colors"
                  >
                    <span className="truncate">{project.path.split('\\').pop()}</span>
                    <span className="text-xs text-muted-foreground ml-2">{project.time}</span>
                  </button>
                ))}
              </div>
            </div>
          </div>

          {/* 底部设置 */}
          <div className="p-3 border-t border-border">
            <button className="w-full flex items-center gap-2 rounded-md px-3 py-2 text-sm text-foreground hover:bg-muted transition-colors">
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"
                />
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"
                />
              </svg>
              <span>设置</span>
            </button>
          </div>
        </aside>

        {/* 主内容区 */}
        <main className="flex-1 flex flex-col">
          {/* 顶部栏 */}
          <header className="h-12 flex items-center justify-between border-b border-border bg-card/80 px-4">
            <div className="flex items-center gap-3">
              <div className="w-6 h-6 rounded bg-foreground flex items-center justify-center">
                <span className="text-xs font-bold text-background">A</span>
              </div>
              <span className="text-sm font-medium">Axiom</span>
            </div>
            <div className="flex items-center gap-2">
              <button className="p-2 rounded hover:bg-muted transition-colors">
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"
                  />
                </svg>
              </button>
            </div>
          </header>

          {/* 内容 */}
          <div className="flex-1 overflow-hidden">{renderPage()}</div>
        </main>
      </div>
    </Router>
  )
}

// 初始化应用
const container = document.getElementById('root')
if (container) {
  const root = createRoot(container)
  root.render(
    <StrictMode>
      <AxiomApp />
    </StrictMode>,
  )
}

export { AxiomApp }
