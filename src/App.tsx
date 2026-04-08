// Axiom - OpenCode Style Replica
// 复刻 OpenCode 界面风格

import { StrictMode, useState, useEffect, createContext, useCallback } from 'react'
import { createRoot } from 'react-dom/client'
import { cn } from '@/lib/utils'
import { Menu, Settings, FileText, ChevronRight, Search, User, LogOut, Moon, Sun } from 'lucide-react'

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
      <div className="flex-1 overflow-y-auto p-6 space-y-4">
        {messages.length === 0 ? (
          <div className="flex items-center justify-center h-full">
            <div className="text-center space-y-4 animate-fadeIn">
              <div className="text-6xl mb-4">🤖</div>
              <h2 className="text-2xl font-semibold text-foreground mb-2">Axiom AI Assistant</h2>
              <p className="text-sm text-muted-foreground max-w-md mx-auto">
                开始新对话，我可以帮助你编写代码、解决问题或提供创意建议
              </p>
              <div className="mt-8">
                <button 
                  onClick={() => setInput('帮我创建一个 React 组件')}
                  className="px-6 py-3 bg-primary text-primary-foreground rounded-lg font-medium hover:bg-primary/90 transition-all duration-200"
                >
                  开始对话
                </button>
              </div>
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
                  'max-w-[80%] rounded-lg px-5 py-3 text-sm',
                  msg.role === 'user'
                    ? 'bg-primary text-primary-foreground shadow-sm'
                    : 'bg-muted text-foreground',
                )}
              >
                <div className="whitespace-pre-wrap">{msg.content}</div>
                {msg.timestamp && <div className="text-xs opacity-50 mt-1 text-right">{msg.timestamp}</div>}
              </div>
            </div>
          ))
        )}
        {isLoading && (
          <div className="flex justify-start">
            <div className="bg-muted rounded-lg px-5 py-3 shadow-sm">
              <div className="flex items-center gap-2 text-sm text-muted-foreground">
                <span className="animate-pulse">●</span>
                <span>思考中...</span>
              </div>
            </div>
          </div>
        )}
      </div>

      {/* 输入框 */}
      <form onSubmit={handleSubmit} className="border-t border-border p-4 bg-card/50">
        <div className="flex gap-2 items-center max-w-3xl mx-auto">
          <input
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            placeholder="输入消息..."
            className="flex-1 rounded-lg border border-border bg-background px-4 py-3 text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all duration-200"
          />
          <button
            type="submit"
            disabled={!input.trim() || isLoading}
            className="inline-flex items-center justify-center rounded-lg bg-primary px-6 py-3 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50 transition-all duration-200"
          >
            发送
          </button>
        </div>
      </form>
    </div>
  )
}

function SettingsPage() {
  return (
    <div className="p-8 max-w-3xl mx-auto">
      <div className="flex items-center justify-between mb-8">
        <h1 className="text-2xl font-semibold text-foreground">设置</h1>
        <button className="text-sm text-muted-foreground hover:text-foreground transition-colors">
          重置为默认
        </button>
      </div>

      <div className="space-y-6">
        {/* 常规设置 */}
        <div className="rounded-xl border border-border bg-card shadow-sm overflow-hidden">
          <div className="px-6 py-4 border-b border-border">
            <h2 className="text-base font-medium text-foreground">常规</h2>
          </div>
          <div className="p-6 space-y-6">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-foreground">深色模式</p>
                <p className="text-xs text-muted-foreground mt-1">切换应用主题</p>
              </div>
              <select className="rounded-lg border border-border bg-background px-4 py-2 text-sm text-foreground focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all duration-200">
                <option value="dark">深色</option>
                <option value="light">浅色</option>
                <option value="system">跟随系统</option>
              </select>
            </div>
            
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium text-foreground">语言</p>
                <p className="text-xs text-muted-foreground mt-1">应用界面语言</p>
              </div>
              <select className="rounded-lg border border-border bg-background px-4 py-2 text-sm text-foreground focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all duration-200">
                <option value="zh-CN">简体中文</option>
                <option value="en-US">English</option>
              </select>
            </div>
          </div>
        </div>

        {/* AI 设置 */}
        <div className="rounded-xl border border-border bg-card shadow-sm overflow-hidden">
          <div className="px-6 py-4 border-b border-border">
            <h2 className="text-base font-medium text-foreground">AI 模型</h2>
          </div>
          <div className="p-6 space-y-6">
            <div>
              <label className="text-sm font-medium text-foreground block mb-2">默认模型</label>
              <select className="w-full rounded-lg border border-border bg-background px-4 py-3 text-sm text-foreground focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all duration-200">
                <option value="claude-sonnet-4-20250514">Claude Sonnet 4</option>
                <option value="gpt-4">GPT-4</option>
                <option value="gpt-3.5">GPT-3.5</option>
              </select>
            </div>
            
            <div>
              <label className="text-sm font-medium text-foreground block mb-2">API 密钥</label>
              <input 
                type="password" 
                placeholder="sk-..." 
                className="w-full rounded-lg border border-border bg-background px-4 py-3 text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all duration-200"
              />
            </div>
          </div>
        </div>

        {/* 关于 */}
        <div className="rounded-xl border border-border bg-card shadow-sm overflow-hidden">
          <div className="px-6 py-4 border-b border-border">
            <h2 className="text-base font-medium text-foreground">关于</h2>
          </div>
          <div className="p-6">
            <div className="flex items-center gap-4 mb-4">
              <div className="w-12 h-12 rounded-full bg-primary flex items-center justify-center">
                <span className="text-lg font-bold text-primary-foreground">A</span>
              </div>
              <div>
                <h3 className="text-sm font-medium text-foreground">Axiom Desktop</h3>
                <p className="text-xs text-muted-foreground">版本 0.1.0</p>
              </div>
            </div>
            <p className="text-sm text-muted-foreground mb-4">
              本地优先的桌面 AI 编程助手
            </p>
            <div className="flex gap-3">
              <button className="text-xs text-muted-foreground hover:text-foreground transition-colors">
                隐私政策
              </button>
              <button className="text-xs text-muted-foreground hover:text-foreground transition-colors">
                服务条款
              </button>
              <button className="text-xs text-muted-foreground hover:text-foreground transition-colors">
                帮助中心
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}

function PreviewPage() {
  return (
    <div className="p-8">
      <div className="flex items-center justify-between mb-8">
        <h1 className="text-2xl font-semibold text-foreground">文件预览</h1>
        <button className="px-4 py-2 bg-muted text-foreground rounded-lg text-sm hover:bg-muted/80 transition-colors">
          上传文件
        </button>
      </div>
      <div className="rounded-xl border border-border bg-card p-12 text-center shadow-sm">
        <div className="flex flex-col items-center justify-center space-y-4">
          <FileText size={48} className="text-muted-foreground" />
          <h3 className="text-lg font-medium text-foreground">选择一个文件来预览</h3>
          <p className="text-sm text-muted-foreground max-w-md">
            支持的文件格式：PDF、图片、代码文件等
          </p>
          <button className="mt-4 px-6 py-3 bg-primary text-primary-foreground rounded-lg font-medium hover:bg-primary/90 transition-all duration-200">
            浏览文件
          </button>
        </div>
      </div>
    </div>
  )
}

// ============ 主应用组件 ============

function AxiomApp() {
  const [pathname, setPathname] = useState(window.location.pathname || '/app')
  const [menuOpen, setMenuOpen] = useState(true)
  const [darkMode, setDarkMode] = useState(true)

  useEffect(() => {
    const handler = () => setPathname(window.location.pathname || '/app')
    window.addEventListener('popstate', handler)
    return () => window.removeEventListener('popstate', handler)
  }, [])

  // 导航项
  const navItems = [
    { path: '/app', label: '对话', icon: <Menu size={18} /> },
    { path: '/craft', label: '预览', icon: <FileText size={18} /> },
    { path: '/app/settings', label: '设置', icon: <Settings size={18} /> },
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
        <aside className={cn(
          "border-r border-border flex flex-col bg-card/50 transition-all duration-300 ease-in-out",
          menuOpen ? "w-64" : "w-20"
        )}>
          {/* 边栏头部 */}
          <div className="h-12 flex items-center justify-between border-b border-border px-4">
            {menuOpen && (
              <div className="flex items-center gap-2">
                <div className="w-6 h-6 rounded bg-primary flex items-center justify-center">
                  <span className="text-xs font-bold text-primary-foreground">A</span>
                </div>
                <span className="text-sm font-medium">Axiom</span>
              </div>
            )}
            <button
              onClick={() => setMenuOpen(!menuOpen)}
              className="p-1.5 rounded hover:bg-muted transition-colors"
            >
              <ChevronRight size={18} className={cn("transition-transform", !menuOpen && "rotate-180")} />
            </button>
          </div>

          {/* 导航区域 */}
          <div className="flex-1 overflow-y-auto">
            {menuOpen && (
              <div className="p-3">
                <div className="text-xs font-medium text-muted-foreground mb-2 px-2">项目和会话</div>
              </div>
            )}

            <nav className="space-y-1 px-2">
              {navItems.map((item) => (
                <button
                  key={item.path}
                  onClick={() => window.history.pushState({}, '', item.path)}
                  className={cn(
                    "w-full flex items-center gap-3 rounded-md px-3 py-2.5 text-sm transition-all duration-200",
                    pathname === item.path
                      ? "bg-primary text-primary-foreground font-medium shadow-sm"
                      : "text-foreground hover:bg-muted",
                    !menuOpen && "justify-center"
                  )}
                >
                  <span className="text-muted-foreground group-hover:text-foreground">{item.icon}</span>
                  {menuOpen && <span>{item.label}</span>}
                </button>
              ))}
            </nav>

            {menuOpen && (
              <div className="p-3 pt-0">
                <div className="text-xs font-medium text-muted-foreground mb-2 px-2 mt-6">
                  最近项目
                </div>
                <div className="space-y-1">
                  {recentProjects.map((project, i) => (
                    <button
                      key={i}
                      className="w-full flex items-center justify-between rounded-md px-3 py-2.5 text-sm text-foreground hover:bg-muted transition-colors group"
                    >
                      <span className="truncate group-hover:text-primary">{project.path.split('\\').pop()}</span>
                      <span className="text-xs text-muted-foreground ml-2">{project.time}</span>
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>

          {/* 底部设置 */}
          <div className="p-3 border-t border-border">
            <div className="space-y-1">
              <button className="w-full flex items-center gap-3 rounded-md px-3 py-2.5 text-sm text-foreground hover:bg-muted transition-colors group">
                <User size={18} className="text-muted-foreground group-hover:text-foreground" />
                {menuOpen && <span>用户</span>}
              </button>
              <button 
                onClick={() => setDarkMode(!darkMode)}
                className="w-full flex items-center gap-3 rounded-md px-3 py-2.5 text-sm text-foreground hover:bg-muted transition-colors group"
              >
                {darkMode ? (
                  <Sun size={18} className="text-muted-foreground group-hover:text-foreground" />
                ) : (
                  <Moon size={18} className="text-muted-foreground group-hover:text-foreground" />
                )}
                {menuOpen && <span>{darkMode ? '浅色模式' : '深色模式'}</span>}
              </button>
              <button className="w-full flex items-center gap-3 rounded-md px-3 py-2.5 text-sm text-foreground hover:bg-muted transition-colors group">
                <LogOut size={18} className="text-muted-foreground group-hover:text-foreground" />
                {menuOpen && <span>退出</span>}
              </button>
            </div>
          </div>
        </aside>

        {/* 主内容区 */}
        <main className="flex-1 flex flex-col">
          {/* 顶部栏 */}
          <header className="h-12 flex items-center justify-between border-b border-border bg-card/80 px-6">
            <div className="flex items-center gap-4">
              <div className="relative">
                <Search size={16} className="absolute left-3 top-1/2 transform -translate-y-1/2 text-muted-foreground" />
                <input 
                  type="text" 
                  placeholder="搜索..." 
                  className="pl-9 pr-4 py-1.5 rounded-lg bg-background border border-border text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:ring-2 focus:ring-primary/50 transition-all duration-200 w-64"
                />
              </div>
            </div>
            <div className="flex items-center gap-3">
              <button className="p-2 rounded hover:bg-muted transition-colors relative">
                <span className="absolute top-1 right-1 w-2 h-2 bg-red-500 rounded-full"></span>
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M15 17h5l-1.405-1.405A2.032 2.032 0 0118 14.158V11a6.002 6.002 0 00-4-5.659V5a2 2 0 10-4 0v.341C7.67 6.165 6 8.388 6 11v3.159c0 .538-.214 1.055-.595 1.436L4 17h5m6 0v1a3 3 0 11-6 0v-1m6 0H9"
                  />
                </svg>
              </button>
              <button className="w-8 h-8 rounded-full bg-muted flex items-center justify-center hover:bg-muted/80 transition-colors">
                <span className="text-xs font-medium">A</span>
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
