# Architecture Decision Records - Axiom

本文档记录 Axiom 项目的关键架构决策，包括技术选型、架构模式和设计权衡。

---

## ADR-001: 桌面框架选择 - Tauri over Electron

### Status

**Accepted** - 2026-04-04

### Context

Axiom 需要选择一个桌面应用框架来实现跨平台支持。主要候选方案：

1. **Electron** - 使用 Web 技术构建桌面应用，成熟生态
2. **Tauri** - Rust 后端 + Web 前端，更轻量
3. **Flutter** - 跨平台 UI 框架，但非 Web 技术栈
4. **原生开发** - 各平台单独开发，成本高

### Decision

选择 **Tauri** 作为桌面框架。

### Rationale

| 维度 | Electron | Tauri | 决策依据 |
|------|----------|-------|----------|
| 安装包大小 | ~150MB+ | ~10-20MB | Tauri 更小，用户体验更好 |
| 内存占用 | ~300-500MB | ~50-100MB | 本地优先应用应保持轻量 |
| 安全性 | Node.js 上下文风险 | Rust + 沙箱隔离 | Tauri 安全模型更严格 |
| 开发体验 | Web 技术栈成熟 | 前端框架兼容好 | 两者接近 |
| 文件系统访问 | 通过 IPC | 原生 Rust 命令 | Tauri 性能更好 |
| 社区成熟度 | 非常成熟 | 快速成长 | Electron 更成熟，但 Tauri 足够 |
| 许可证 | MIT | Apache 2.0 / MIT | 都可接受 |

### Consequences

- **正面**：
  - 安装包小，下载和安装体验好
  - 内存占用低，适合长时间运行
  - Rust 后端提供更好的安全性和性能
  - 符合"本地优先"的产品定位

- **负面**：
  - 社区和生态不如 Electron 成熟
  - 需要 Rust 开发能力
  - 部分 npm 包可能需要适配

### Alternatives Considered

- **Electron**：如果团队没有 Rust 经验，或需要使用大量 Node.js 原生模块，可以考虑 Electron
- **Flutter**：如果需要移动端支持，可以评估 Flutter

---

## ADR-002: 前端框架选择 - React + TypeScript

### Status

**Accepted** - 2026-04-04

### Context

需要选择前端框架来构建桌面应用的 UI。主要候选：

1. **React** - 最流行的前端框架，生态丰富
2. **Vue** - 渐进式框架，学习曲线平缓
3. **Svelte** - 编译时框架，性能好
4. **Solid** - 细粒度响应式，性能优秀

### Decision

选择 **React + TypeScript** 作为前端框架。

### Rationale

1. **生态成熟度**：React 拥有最丰富的 UI 组件库和工具链
2. **人才可获得性**：React 开发者数量最多，招聘容易
3. **TypeScript 支持**：React + TS 集成成熟，类型安全
4. **Tauri 集成**：Tauri 官方推荐 React/Vue/Svelte，React 优先
5. **状态管理**：Zustand/Jotai 等轻量状态管理适合桌面应用
6. **UI 组件库**：shadcn/ui、Radix UI 等现代组件库支持

### Technology Choices

```
前端技术栈：
├── React 18+          # UI 框架
├── TypeScript 5+      # 类型安全
├── Vite              # 构建工具（Tauri 默认）
├── Tailwind CSS      # 样式方案
├── shadcn/ui         # UI 组件库（基于 Radix）
├── Zustand           # 状态管理（轻量）
├── React Query       # 服务端状态（模型 API）
└── react-markdown    # Markdown 渲染
```

### Consequences

- **正面**：
  - 开发效率高，组件复用性好
  - 类型安全减少运行时错误
  - 丰富的开源组件和工具

- **负面**：
  - React 本身有一定学习曲线
  - 需要处理 React 18 并发特性兼容

---

## ADR-003: 本地存储方案 - SQLite

### Status

**Accepted** - 2026-04-04

### Context

Axiom 需要本地存储会话数据、消息历史、配置信息等。主要候选：

1. **SQLite** - 嵌入式关系数据库
2. **JSON 文件** - 简单文件存储
3. **IndexedDB** - 浏览器端数据库（通过 WebView）
4. **RocksDB** - 高性能 KV 存储

### Decision

选择 **SQLite** 作为本地存储方案。

### Rationale

1. **数据结构复杂**：会话和消息有嵌套关系，关系模型更适合
2. **查询能力**：需要按时间、内容、工作区等维度查询
3. **可靠性**：SQLite 是单文件数据库，备份和恢复简单
4. **性能**：对于桌面应用的数据量（万级消息），SQLite 性能足够
5. **工具成熟**：sql.js（浏览器端）和 rusqlite（Rust 端）都成熟
6. **跨平台**：SQLite 文件格式跨平台一致

### Data Model

```sql
-- 会话表
CREATE TABLE sessions (
    id TEXT PRIMARY KEY,
    name TEXT,
    workspace_path TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 消息表
CREATE TABLE messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    role TEXT NOT NULL, -- 'user' | 'assistant' | 'system'
    content TEXT NOT NULL,
    tool_calls JSON,    -- 工具调用请求
    tool_results JSON,  -- 工具调用结果
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES sessions(id)
);

-- 操作审计日志
CREATE TABLE audit_logs (
    id TEXT PRIMARY KEY,
    session_id TEXT,
    action TEXT NOT NULL,      -- 'file_read' | 'file_edit' | 'command_execute'
    target TEXT NOT NULL,      -- 文件路径或命令
    details JSON,              -- 详细信息
    user_decision TEXT,        -- 'approved' | 'rejected'
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- 索引
CREATE INDEX idx_messages_session ON messages(session_id, created_at);
CREATE INDEX idx_audit_session ON audit_logs(session_id, created_at);
```

### Consequences

- **正面**：
  - 结构化存储，查询灵活
  - 单文件数据库，备份简单
  - 事务支持，数据一致性有保障

- **负面**：
  - 需要数据库迁移管理
  - 比 JSON 文件略复杂

---

## ADR-004: 模型提供商抽象 - Provider Interface

### Status

**Accepted** - 2026-04-04

### Context

MVP 首选 Anthropic Claude，但需要为未来支持多模型做准备。需要设计模型提供商抽象层。

### Decision

定义 **ModelProvider** 接口，实现提供商抽象。

### Design

```typescript
// 模型提供商接口
interface ModelProvider {
  readonly name: string;
  readonly models: ModelInfo[];

  // 流式对话
  chat(request: ChatRequest): AsyncGenerator<ChatStreamEvent>;

  // 验证配置
  validateConfig(): Promise<boolean>;

  // 获取配置模式
  getConfigSchema(): JSONSchema;
}

// 对话请求
interface ChatRequest {
  messages: Message[];
  tools?: ToolDefinition[];
  system?: string;
  temperature?: number;
  maxTokens?: number;
}

// 流式事件
type ChatStreamEvent =
  | { type: 'content_start' }
  | { type: 'content_delta'; delta: string }
  | { type: 'content_end' }
  | { type: 'tool_use'; tool: ToolCall }
  | { type: 'error'; error: Error }
  | { type: 'done'; usage: UsageStats };
```

### Provider Implementations

MVP 阶段实现：
1. **AnthropicProvider** - Claude 系列模型
2. **OpenAIProvider** - GPT 系列模型（备选）

未来扩展：
- **OllamaProvider** - 本地模型
- **GroqProvider** - 高速推理
- **AzureProvider** - 企业部署

### Consequences

- **正面**：
  - 解耦模型依赖，易于扩展
  - 统一的错误处理和重试逻辑
  - 支持未来多模型切换

- **负面**：
  - 增加抽象层复杂度
  - 不同模型的特性差异需要抹平

---

## ADR-005: 工具执行架构 - Tool Registry Pattern

### Status

**Accepted** - 2026-04-04

### Context

AI 需要调用文件操作和终端执行等工具。需要设计安全、可扩展的工具执行架构。

### Decision

采用 **Tool Registry** 模式，统一管理工具定义和执行。

### Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Renderer Process                        │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐     │
│  │   Chat UI   │───>│  AI Engine  │───>│ Tool Runner │     │
│  └─────────────┘    └─────────────┘    └──────┬──────┘     │
└─────────────────────────────────────────────────┼───────────┘
                                                   │ IPC
┌─────────────────────────────────────────────────┼───────────┐
│                      Main Process               │           │
│  ┌─────────────┐    ┌─────────────┐    ┌───────▼──────┐   │
│  │ Tool Router │<───│Tool Registry│<───│Tool Handlers │   │
│  └──────┬──────┘    └─────────────┘    └──────────────┘   │
│         │                                                    │
│  ┌──────▼──────┐    ┌─────────────┐    ┌─────────────┐     │
│  │FileOperator │    │TermExecutor │    │AuditLogger  │     │
│  └─────────────┘    └─────────────┘    └─────────────┘     │
└─────────────────────────────────────────────────────────────┘
```

### Tool Definition

```typescript
interface Tool {
  name: string;
  description: string;
  parameters: JSONSchema;

  // 风险等级
  riskLevel: 'low' | 'medium' | 'high';

  // 执行前检查（可选）
  validate?(params: unknown): Promise<ValidationResult>;

  // 执行
  execute(params: unknown): Promise<ToolResult>;
}

interface ToolResult {
  success: boolean;
  data?: unknown;
  error?: string;

  // 需要用户确认的变更
  confirmation?: {
    type: 'file_edit' | 'command_execute';
    preview: string;  // diff 或命令预览
    riskNote?: string;
  };
}
```

### MVP Tools

| 工具名称 | 风险等级 | 需确认 | 说明 |
|----------|----------|--------|------|
| read_file | low | 否 | 读取文件内容 |
| list_files | low | 否 | 列出目录内容 |
| search_files | low | 否 | 搜索文件内容 |
| write_file | high | 是 | 写入/编辑文件 |
| delete_file | high | 是 | 删除文件 |
| execute_command | medium | 条件 | 执行终端命令 |

### Consequences

- **正面**：
  - 工具定义统一，易于管理和审计
  - 风险等级明确，确认逻辑集中
  - 易于添加新工具

- **负面**：
  - 增加抽象层，开发量略增
  - 工具间协作需要额外设计

---

## ADR-006: 进程间通信 - Tauri Commands + Events

### Status

**Accepted** - 2026-04-04

### Context

桌面应用需要在主进程（Rust）和渲染进程（Web）之间进行通信。

### Decision

使用 **Tauri Commands** 进行请求-响应通信，使用 **Tauri Events** 进行异步通知。

### Communication Patterns

```rust
// Tauri Command（请求-响应）
#[tauri::command]
async fn read_file(path: String, workspace: String) -> Result<FileContent, String> {
    // 实现
}

#[tauri::command]
async fn execute_command(cmd: String, cwd: String) -> Result<CommandResult, String> {
    // 实现
}
```

```typescript
// 前端调用
const content = await invoke<FileContent>('read_file', {
  path: '/src/main.ts',
  workspace: '/path/to/project'
});

// 事件监听（异步通知）
listen<CommandEvent>('command_output', (event) => {
  // 处理终端输出
});
```

### IPC Security

- 所有 IPC 调用经过 Tauri 的权限系统
- 使用 `capabilities` 配置限制前端可调用的命令
- 敏感操作需要额外的运行时权限检查

### Consequences

- **正面**：
  - 类型安全（Rust 和 TypeScript 都有类型定义）
  - 性能好（序列化开销低）
  - 安全性高（内置权限系统）

- **负面**：
  - 需要维护两端的类型定义同步
  - 调试不如本地函数直观

---

## ADR-007: 终端执行方案 - PTY 管理

### Status

**Accepted** - 2026-04-04

### Context

需要执行终端命令并实时流式输出。主要候选：

1. **直接执行** - 使用 `std::process::Command`
2. **PTY 管理** - 使用伪终端，支持交互式命令
3. **集成终端** - 嵌入完整的终端模拟器

### Decision

采用 **PTY 管理**方案，使用 `portable-pty` crate。

### Rationale

1. **交互式命令支持**：部分命令需要用户输入（如 git auth）
2. **流式输出**：实时获取 stdout/stderr
3. **跨平台**：`portable-pty` 支持 Windows/macOS/Linux
4. **控制能力**：支持发送信号、终止进程

### Implementation

```rust
use portable_pty::{native_pty_system, PtySize, CommandBuilder};

pub struct TerminalSession {
    pty: Box<dyn Pty>,
    reader: Box<dyn io::Read>,
}

impl TerminalSession {
    pub fn new(shell: &str, cwd: &Path) -> Result<Self, Error> {
        let pty_system = native_pty_system();
        let pair = pty_system.openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let cmd = CommandBuilder::new(shell);
        cmd.cwd(cwd);

        let _child = pair.slave.spawn_command(cmd)?;
        let reader = pair.master.try_clone_reader()?;

        Ok(Self {
            pty: pair.master,
            reader: Box::new(reader),
        })
    }

    pub fn read_output(&mut self) -> io::Result<String> {
        // 非阻塞读取
    }

    pub fn write_input(&mut self, input: &str) -> io::Result<()> {
        self.pty.write_all(input.as_bytes())
    }

    pub fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        self.pty.resize(PtySize { rows, cols, .. })
    }
}
```

### Consequences

- **正面**：
  - 支持交互式命令
  - 流式输出实时性好
  - 跨平台一致

- **负面**：
  - 比 `std::process::Command` 略复杂
  - 需要处理 PTY 特有的问题（如窗口大小）

---

## ADR-008: 安全架构 - 多层防御

### Status

**Accepted** - 2026-04-04

### Context

AI 能够操作文件和执行命令，需要设计完善的安全机制防止恶意行为。

### Decision

采用**多层防御**架构，从模型输出到系统执行层层验证。

### Security Layers

```
┌─────────────────────────────────────────────────────────────┐
│ Layer 1: Model Output Validation                            │
│ - 验证 AI 输出格式                                           │
│ - 检测异常模式（如超长命令、大量删除）                          │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│ Layer 2: Tool Parameter Validation                          │
│ - JSON Schema 验证参数                                       │
│ - 路径规范化（防止路径遍历）                                   │
│ - 命令白名单/黑名单检查                                       │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│ Layer 3: Risk-Based Confirmation                            │
│ - 高风险操作弹窗确认                                          │
│ - 显示操作详情和风险说明                                      │
│ - 用户批准/拒绝                                               │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│ Layer 4: Execution Sandbox (Optional)                       │
│ - 限制文件系统访问范围（仅工作区）                             │
│ - 命令执行资源限制（超时、内存）                               │
│ - 可选：容器化隔离（未来）                                     │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│ Layer 5: Audit Logging                                      │
│ - 记录所有操作和结果                                          │
│ - 记录用户确认决策                                            │
│ - 支持审计回溯                                               │
└─────────────────────────────────────────────────────────────┘
```

### Key Security Rules

1. **路径限制**：所有文件操作必须在当前工作区内
2. **路径规范化**：处理 `..`、符号链接等，防止路径遍历
3. **危险命令检测**：基于模式匹配检测 rm、sudo、format 等
4. **敏感文件保护**：拒绝访问 .env、credentials 等敏感文件
5. **API 密钥隔离**：密钥存储在系统密钥链，不在配置文件明文存储

### Consequences

- **正面**：
  - 多层保护，即使一层失效也有后续保护
  - 用户始终有最终控制权
  - 完整审计记录支持安全分析

- **负面**：
  - 增加开发复杂度
  - 部分操作可能影响用户体验（确认弹窗）

---

## Summary

| ADR | 决策 | 核心原因 |
|-----|------|----------|
| ADR-001 | Tauri | 轻量、安全、本地优先 |
| ADR-002 | React + TypeScript | 生态成熟、类型安全 |
| ADR-003 | SQLite | 结构化存储、查询能力 |
| ADR-004 | Provider Interface | 解耦模型依赖、易扩展 |
| ADR-005 | Tool Registry | 统一管理、安全审计 |
| ADR-006 | Tauri Commands + Events | 类型安全、性能好 |
| ADR-007 | PTY 管理 | 支持交互式命令 |
| ADR-008 | 多层防御 | 安全可控 |
