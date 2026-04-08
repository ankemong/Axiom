import { useState } from 'react'
import { TitleBar } from './TitleBar'
import { MessageSquare, Plus, Edit, Grid, Clock, Settings, Sparkles, ChevronDown, Paperclip, Mic, Send, Globe, Shield, MoreVertical } from '../../components/ui/lucide-react'
import { useSessionStore } from '../../stores/sessionStore'
import { cn } from '../../lib/utils'

// 模拟线程数据
const mockThreads = [
  { id: '1', title: '我想开发类似于 codex 桌面应...', time: '4 天', group: 'Axiom' },
  { id: '2', title: '帮我解决桌面应用程序窗口无...', time: '1 周', group: 'Axiom' },
  { id: '3', title: '启动结构化开发工作流」) PM...', time: '2 周', group: 'Axiom' },
  { id: '4', title: 'Spawn a subagent to explore ...', time: '2 周', group: 'Axiom' },
  { id: '5', title: '查看 E:\\Axiom\\.trae\\specs\\app...', time: '2 周', group: 'Axiom' },
  { id: '6', title: 'flowchart TD subgraph Prep{1...', time: '2 周', group: 'Axiom' },
  { id: '7', title: '审查项目逻辑并提出修复建议...', time: '2 周', group: 'Axiom' },
  { id: '8', title: '解决 VS Code UI 定制问题', time: '2 周', group: 'Axiom' },
  { id: '9', title: '你是一位任务规划师 (Task PL...', time: '5 天', group: 'Axiom' },
  { id: '10', title: '添加 Chat Customizations 多...', time: '6 天', group: 'Axiom' },
]

function ThreadItem({ thread, isActive, onClick }: { thread: typeof mockThreads[0]; isActive: boolean; onClick: () => void }) {
  return (
    <div
      className={cn(
        'group flex items-start gap-3 px-3 py-2.5 rounded-lg cursor-pointer transition-all duration-200',
        isActive 
          ? 'bg-muted/80' 
          : 'hover:bg-muted/50'
      )}
      onClick={onClick}
    >
      <div className="flex-1 min-w-0">
        <p className={cn(
          'text-sm truncate text-left',
          isActive ? 'text-foreground font-medium' : 'text-muted-foreground'
        )}>
          {thread.title}
        </p>
        <p className="text-xs text-muted-foreground mt-0.5">{thread.time}</p>
      </div>
    </div>
  )
}

function ThreadGroup({ title, threads, activeThreadId, onThreadClick }: { title: string; threads: typeof mockThreads; activeThreadId: string; onThreadClick: (id: string) => void }) {
  return (
    <div className="mb-4">
      <div className="flex items-center gap-2 px-3 mb-2">
        <MessageSquare className="w-3.5 h-3.5 text-muted-foreground" />
        <span className="text-xs font-medium text-muted-foreground">{title}</span>
      </div>
      <div className="space-y-0.5">
        {threads.map((thread) => (
          <ThreadItem
            key={thread.id}
            thread={thread}
            isActive={thread.id === activeThreadId}
            onClick={() => onThreadClick(thread.id)}
          />
        ))}
      </div>
    </div>
  )
}

export function MainLayout() {
  const { activeSessionId, setActiveSession } = useSessionStore()
  const [activeThreadId, setActiveThreadId] = useState<string>('1')

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-background">
      {/* Top: Title Bar */}
      <TitleBar />

      {/* Main Content */}
      <div className="flex flex-1 min-h-0">
        {/* Left Sidebar - Thread List */}
        <div className="w-72 border-r border-border bg-sidebar flex flex-col">
          {/* Menu Items */}
          <div className="flex flex-col gap-1 p-2">
            <button className="flex items-center gap-2 px-3 py-2 rounded-lg bg-muted">
              <Edit className="w-4 h-4" />
              <span className="text-sm font-medium">新线程</span>
            </button>
            <button className="flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-muted/50 transition-colors">
              <Grid className="w-4 h-4" />
              <span className="text-sm">技能和应用</span>
            </button>
            <button className="flex items-center gap-2 px-3 py-2 rounded-lg hover:bg-muted/50 transition-colors">
              <Clock className="w-4 h-4" />
              <span className="text-sm">自动化</span>
            </button>
          </div>

          {/* Thread List */}
          <div className="flex-1 overflow-y-auto p-2">
            <ThreadGroup
              title="Axiom"
              threads={mockThreads.slice(0, 8)}
              activeThreadId={activeThreadId}
              onThreadClick={setActiveThreadId}
            />
            <ThreadGroup
              title="Axiom"
              threads={mockThreads.slice(8)}
              activeThreadId={activeThreadId}
              onThreadClick={setActiveThreadId}
            />
          </div>

          {/* Footer */}
          <div className="border-t border-border p-2">
            <button className="w-full flex items-center gap-2 px-2 py-1.5 rounded-md hover:bg-muted/50 transition-colors">
              <Settings className="w-3.5 h-3.5 text-muted-foreground" />
              <span className="text-xs text-muted-foreground">设置</span>
            </button>
          </div>
        </div>

        {/* Main Content Area */}
        <div className="flex-1 flex flex-col min-w-0 bg-background">
          {/* Header */}
          <div className="flex items-center justify-between px-4 py-3 border-b border-border">
            <div className="flex items-center gap-2">
              <h1 className="text-sm font-medium">新线程</h1>
            </div>
            <div className="flex items-center gap-1">
              <button className="p-1.5 rounded-md hover:bg-muted/50 transition-colors">
                <MessageSquare className="w-4 h-4 text-muted-foreground" />
              </button>
              <button className="p-1.5 rounded-md hover:bg-muted/50 transition-colors">
                <MoreVertical className="w-4 h-4 text-muted-foreground" />
              </button>
            </div>
          </div>

          {/* Empty State */}
          <div className="flex-1 flex items-center justify-center p-8">
            <div className="text-center">
              <div className="w-16 h-16 mx-auto mb-4 rounded-2xl bg-gradient-to-br from-blue-500/10 to-purple-500/10 flex items-center justify-center">
                <MessageSquare className="w-8 h-8 text-muted-foreground" />
              </div>
              <h2 className="text-xl font-semibold mb-1">开始构建</h2>
              <div className="flex items-center justify-center gap-1 text-muted-foreground">
                <span className="text-sm">Axiom</span>
                <ChevronDown className="w-3.5 h-3.5" />
              </div>
            </div>
          </div>

          {/* Input Area */}
          <div className="p-4">
            <div className="max-w-3xl mx-auto">
              <div className="relative bg-card border border-border rounded-2xl shadow-sm">
                <div className="p-4">
                  <textarea
                    placeholder="Ask Codex anything, @ to add files, / for commands, $ for skills"
                    className="w-full bg-transparent border-none outline-none resize-none text-foreground placeholder:text-muted-foreground text-sm leading-relaxed"
                    rows={3}
                  />
                </div>
                
                {/* Toolbar */}
                <div className="flex items-center justify-between px-4 pb-3">
                  <div className="flex items-center gap-2">
                    <button className="p-1.5 rounded-md hover:bg-muted/50 transition-colors">
                      <Plus className="w-4 h-4 text-muted-foreground" />
                    </button>
                    <div className="flex items-center gap-1 px-2 py-1 rounded-md bg-muted/30 hover:bg-muted/50 transition-colors cursor-pointer">
                      <Sparkles className="w-3.5 h-3.5 text-muted-foreground" />
                      <span className="text-xs text-muted-foreground">GPT-4</span>
                      <ChevronDown className="w-3 h-3 text-muted-foreground" />
                    </div>
                    <div className="flex items-center gap-1 px-2 py-1 rounded-md bg-muted/30 hover:bg-muted/50 transition-colors cursor-pointer">
                      <Globe className="w-3.5 h-3.5 text-muted-foreground" />
                      <span className="text-xs text-muted-foreground">基础</span>
                      <ChevronDown className="w-3 h-3 text-muted-foreground" />
                    </div>
                  </div>
                  
                  <div className="flex items-center gap-2">
                    <button className="p-1.5 rounded-md hover:bg-muted/50 transition-colors">
                      <Mic className="w-4 h-4 text-muted-foreground" />
                    </button>
                    <button className="p-2 rounded-lg bg-primary text-primary-foreground hover:bg-primary/90 transition-colors shadow-sm">
                      <Send className="w-4 h-4" />
                    </button>
                  </div>
                </div>
              </div>
              
              {/* Bottom Actions */}
              <div className="flex items-center justify-center gap-4 mt-3 text-xs text-muted-foreground">
                <div className="flex items-center gap-1">
                  <Paperclip className="w-3 h-3" />
                  <span>本地</span>
                  <ChevronDown className="w-3 h-3" />
                </div>
                <div className="flex items-center gap-1">
                  <Shield className="w-3 h-3" />
                  <span>完全访问权限</span>
                  <ChevronDown className="w-3 h-3" />
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
