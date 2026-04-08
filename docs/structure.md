# Project Structure - Axiom

本文档定义 Axiom 项目的目录结构、模块边界、命名规范和工程约定。

---

## Directory Organization

```
axiom/
├── src-tauri/                    # Rust 后端（Tauri Main Process）
│   ├── src/
│   │   ├── main.rs              # 应用入口
│   │   ├── lib.rs               # 库导出
│   │   ├── commands/            # Tauri Commands（IPC 处理）
│   │   │   ├── mod.rs
│   │   │   ├── file.rs          # 文件操作命令
│   │   │   ├── terminal.rs      # 终端执行命令
│   │   │   ├── session.rs       # 会话管理命令
│   │   │   └── config.rs        # 配置管理命令
│   │   ├── tools/               # 工具实现
│   │   │   ├── mod.rs
│   │   │   ├── file_reader.rs   # 文件读取工具
│   │   │   ├── file_writer.rs   # 文件写入工具
│   │   │   ├── command_exec.rs  # 命令执行工具
│   │   │   └── registry.rs      # 工具注册中心
│   │   ├── security/            # 安全层
│   │   │   ├── mod.rs
│   │   │   ├── path_validator.rs # 路径验证
│   │   │   ├── command_checker.rs # 命令检查
│   │   │   └── audit_log.rs     # 审计日志
│   │   ├── pty/                 # PTY 管理
│   │   │   ├── mod.rs
│   │   │   └── session.rs       # 终端会话
│   │   ├── db/                  # 数据库层
│   │   │   ├── mod.rs
│   │   │   ├── schema.rs        # SQLite schema
│   │   │   ├── sessions.rs      # 会话存储
│   │   │   └── messages.rs      # 消息存储
│   │   ├── providers/           # 模型提供商
│   │   │   ├── mod.rs
│   │   │   ├── trait.rs         # Provider trait
│   │   │   ├── anthropic.rs     # Anthropic 实现
│   │   │   └── openai.rs        # OpenAI 实现
│   │   └── utils/               # 工具函数
│   │       ├── mod.rs
│   │       └── paths.rs         # 路径处理
│   ├── Cargo.toml               # Rust 依赖
│   ├── tauri.conf.json          # Tauri 配置
│   └── capabilities/            # Tauri 权限配置
│       └── default.json
│
├── src/                          # 前端源码（React）
│   ├── main.tsx                 # 应用入口
│   ├── App.tsx                  # 根组件
│   ├── vite-env.d.ts            # Vite 类型声明
│   │
│   ├── components/              # UI 组件
│   │   ├── ui/                  # 基础 UI 组件（shadcn/ui）
│   │   │   ├── button.tsx
│   │   │   ├── dialog.tsx
│   │   │   ├── input.tsx
│   │   │   ├── scroll-area.tsx
│   │   │   └── ...
│   │   ├── chat/                # 聊天相关组件
│   │   │   ├── ChatContainer.tsx
│   │   │   ├── MessageList.tsx
│   │   │   ├── MessageItem.tsx
│   │   │   ├── MessageInput.tsx
│   │   │   ├── CodeBlock.tsx
│   │   │   └── MarkdownRenderer.tsx
│   │   ├── workspace/           # 工作区相关组件
│   │   │   ├── WorkspacePanel.tsx
│   │   │   ├── FileTree.tsx
│   │   │   └── WorkspaceHeader.tsx
│   │   ├── session/             # 会话相关组件
│   │   │   ├── SessionList.tsx
│   │   │   ├── SessionItem.tsx
│   │   │   └── SessionCreateDialog.tsx
│   │   ├── terminal/            # 终端相关组件
│   │   │   ├── TerminalOutput.tsx
│   │   │   └── CommandConfirmDialog.tsx
│   │   ├── diff/                # Diff 预览组件
│   │   │   ├── DiffViewer.tsx
│   │   │   └── DiffPreviewDialog.tsx
│   │   └── layout/              # 布局组件
│   │       ├── Sidebar.tsx
│   │       ├── MainLayout.tsx
│   │       └── TitleBar.tsx
│   │
│   ├── hooks/                   # React Hooks
│   │   ├── useSession.ts        # 会话状态
│   │   ├── useWorkspace.ts      # 工作区状态
│   │   ├── useChat.ts           # 聊天逻辑
│   │   ├── useTerminal.ts       # 终端状态
│   │   ├── useSettings.ts       # 设置状态
│   │   └── useTauri.ts          # Tauri IPC 封装
│   │
│   ├── stores/                  # Zustand 状态管理
│   │   ├── sessionStore.ts      # 会话状态
│   │   ├── workspaceStore.ts    # 工作区状态
│   │   ├── chatStore.ts         # 聊天状态
│   │   ├── settingsStore.ts     # 设置状态
│   │   └── uiStore.ts           # UI 状态（对话框等）
│   │
│   ├── services/                # 服务层
│   │   ├── api/                 # API 服务
│   │   │   ├── anthropic.ts     # Anthropic API
│   │   │   ├── openai.ts        # OpenAI API
│   │   │   └── provider.ts      # Provider 抽象
│   │   ├── ipc/                 # IPC 调用封装
│   │   │   ├── file.ts          # 文件操作 IPC
│   │   │   ├── terminal.ts      # 终端 IPC
│   │   │   ├── session.ts       # 会话 IPC
│   │   │   └── config.ts        # 配置 IPC
│   │   └── storage/             # 前端存储
│   │       └── preferences.ts   # 用户偏好
│   │
│   ├── types/                   # TypeScript 类型定义
│   │   ├── session.ts           # 会话类型
│   │   ├── message.ts           # 消息类型
│   │   ├── workspace.ts         # 工作区类型
│   │   ├── tool.ts              # 工具类型
│   │   ├── provider.ts          # 模型提供商类型
│   │   └── ipc.ts               # IPC 类型
│   │
│   ├── utils/                   # 工具函数
│   │   ├── cn.ts                # classnames 工具
│   │   ├── format.ts            # 格式化工具
│   │   └── validation.ts        # 验证工具
│   │
│   ├── lib/                     # 库和配置
│   │   ├── utils.ts             # shadcn/ui 工具
│   │   └── constants.ts         # 常量定义
│   │
│   └── styles/                  # 样式文件
│       ├── globals.css          # 全局样式
│       └── themes/              # 主题配置
│           └── default.css
│
├── tests/                        # 测试目录
│   ├── unit/                    # 单元测试
│   │   ├── rust/                # Rust 单元测试（通常在 src 内）
│   │   └── ts/                  # TypeScript 单元测试
│   │       ├── components/
│   │       ├── hooks/
│   │       └── utils/
│   ├── integration/             # 集成测试
│   │   ├── ipc/                 # IPC 集成测试
│   │   └── db/                  # 数据库集成测试
│   └── e2e/                     # 端到端测试
│       ├── playwright.config.ts
│       └── specs/
│           ├── chat.spec.ts
│           ├── workspace.spec.ts
│           └── session.spec.ts
│
├── docs/                         # 文档目录
│   ├── product.md               # 产品定义
│   ├── requirements.md          # 需求文档
│   ├── architecture.md          # 架构决策
│   ├── structure.md             # 项目结构（本文档）
│   └── development.md           # 开发指南
│
├── .github/                      # GitHub 配置
│   ├── workflows/               # CI/CD
│   │   ├── ci.yml               # 持续集成
│   │   └── release.yml          # 发布流程
│   └── ISSUE_TEMPLATE/
│
├── scripts/                      # 构建和工具脚本
│   ├── build.sh                 # 构建脚本
│   └── dev.sh                   # 开发启动脚本
│
├── package.json                  # Node.js 依赖
├── pnpm-lock.yaml               # pnpm 锁文件
├── tsconfig.json                # TypeScript 配置
├── vite.config.ts               # Vite 配置
├── tailwind.config.js           # Tailwind 配置
├── postcss.config.js            # PostCSS 配置
├── .eslintrc.cjs                # ESLint 配置
├── .prettierrc                  # Prettier 配置
├── .gitignore                   # Git 忽略文件
└── README.md                    # 项目说明
```

---

## Naming Conventions

### 文件命名

| 类型 | 规范 | 示例 |
|------|------|------|
| React 组件 | PascalCase | `MessageList.tsx`, `ChatContainer.tsx` |
| React Hook | camelCase + use 前缀 | `useSession.ts`, `useWorkspace.ts` |
| Zustand Store | camelCase + Store 后缀 | `sessionStore.ts`, `chatStore.ts` |
| TypeScript 类型 | camelCase | `session.ts`, `message.ts` |
| 工具函数 | camelCase | `format.ts`, `validation.ts` |
| Rust 模块 | snake_case | `file_reader.rs`, `command_exec.rs` |
| 测试文件 | 源文件名 + .test/.spec | `MessageList.test.tsx` |

### 代码命名

| 类型 | 规范 | 示例 |
|------|------|------|
| React 组件 | PascalCase | `MessageList`, `ChatContainer` |
| React Hook | use + PascalCase | `useSession`, `useWorkspace` |
| TypeScript 接口 | PascalCase | `Session`, `Message`, `ToolCall` |
| TypeScript 类型别名 | PascalCase | `MessageRole`, `ToolResult` |
| TypeScript 枚举 | PascalCase | `RiskLevel`, `ProviderType` |
| 常量 | UPPER_SNAKE_CASE | `MAX_FILE_SIZE`, `DEFAULT_TIMEOUT` |
| 函数/方法 | camelCase | `sendMessage`, `executeCommand` |
| 变量 | camelCase | `currentSession`, `isLoading` |
| 私有变量 | 下划线前缀 | `_internalState` |
| Rust 结构体 | PascalCase | `FileReader`, `TerminalSession` |
| Rust 枚举 | PascalCase | `ToolResult`, `RiskLevel` |
| Rust 函数 | snake_case | `read_file`, `execute_command` |
| Rust 常量 | UPPER_SNAKE_CASE | `MAX_FILE_SIZE` |

---

## Import Patterns

### 前端 Import 顺序

```typescript
// 1. React 和外部库
import React, { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/tauri'
import { listen } from '@tauri-apps/api/event'

// 2. 内部组件（@/ 别名）
import { Button } from '@/components/ui/button'
import { MessageList } from '@/components/chat/MessageList'

// 3. Hooks
import { useSession } from '@/hooks/useSession'
import { useWorkspace } from '@/hooks/useWorkspace'

// 4. Stores
import { useSessionStore } from '@/stores/sessionStore'

// 5. 类型
import type { Message, Session } from '@/types'

// 6. 工具函数
import { cn } from '@/utils/cn'

// 7. 样式
import styles from './styles.module.css'
```

### Rust Import 顺序

```rust
// 1. 标准库
use std::path::{Path, PathBuf};
use std::collections::HashMap;

// 2. 外部 crate
use serde::{Deserialize, Serialize};
use tauri::command;

// 3. 内部模块
use crate::tools::registry::ToolRegistry;
use crate::security::path_validator::validate_path;
```

---

## Module Boundaries

### 模块依赖关系

```
┌─────────────────────────────────────────────────────────────┐
│                    Frontend (Renderer)                       │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐        │
│  │ Components  │──│   Hooks     │──│   Stores    │        │
│  └─────────────┘  └──────┬──────┘  └──────┬──────┘        │
│                          │                 │                │
│                   ┌──────▼──────┐  ┌──────▼──────┐        │
│                   │  Services   │──│   Types     │        │
│                   └──────┬──────┘  └─────────────┘        │
└───────────────────────────┼─────────────────────────────────┘
                            │ IPC (@tauri-apps/api)
┌───────────────────────────┼─────────────────────────────────┐
│                    Backend (Main Process)                    │
│  ┌─────────────┐  ┌──────▼──────┐  ┌─────────────┐        │
│  │  Commands   │──│    Tools    │──│  Security   │        │
│  └─────────────┘  └──────┬──────┘  └─────────────┘        │
│                          │                                   │
│                   ┌──────▼──────┐  ┌─────────────┐        │
│                   │     DB      │──│  Providers  │        │
│                   └─────────────┘  └─────────────┘        │
└─────────────────────────────────────────────────────────────┘
```

### 模块边界规则

| 模块 | 可依赖 | 不可依赖 |
|------|--------|----------|
| Components | Types, Utils, UI | Services, Stores (直接) |
| Hooks | Services, Stores, Types | Components (直接) |
| Stores | Services, Types | Components |
| Services | Types, IPC | Components, Stores |
| Commands | Tools, Security, DB | Frontend 模块 |
| Tools | Security, Types | Commands, Providers |
| Security | Types | Tools, Commands, Providers |

### 跨进程通信

- **前端 → 后端**：通过 `invoke()` 调用 Tauri Commands
- **后端 → 前端**：通过 `emit()` 发送 Tauri Events
- **类型共享**：前端 Types 目录定义，Rust 端保持对应结构

---

## Code Size Guidelines

| 指标 | 限制 | 说明 |
|------|------|------|
| 单文件行数 | < 400 行 | 超过则考虑拆分 |
| 单函数行数 | < 50 行 | 复杂逻辑提取子函数 |
| 嵌套深度 | < 4 层 | 使用早返回减少嵌套 |
| 组件行数 | < 300 行 | 拆分子组件 |
| 参数数量 | < 5 个 | 超过则使用对象参数 |
| React 组件内状态 | < 5 个 | 考虑使用 Store |

---

## Test Organization

### 单元测试

- **Rust**：测试代码放在源文件内的 `#[cfg(test)] mod tests { ... }`
- **TypeScript**：测试文件放在 `tests/unit/ts/` 目录，与源码结构对应

### 集成测试

- **Rust**：放在 `tests/integration/` 目录
- **TypeScript**：测试前端与后端的 IPC 交互

### E2E 测试

- 使用 Playwright
- 测试文件放在 `tests/e2e/specs/`
- 配置文件：`tests/e2e/playwright.config.ts`

---

## Documentation Standards

### 文档位置

| 文档类型 | 位置 | 说明 |
|----------|------|------|
| 产品文档 | `docs/product.md` | 产品定义、用户画像、功能范围 |
| 需求文档 | `docs/requirements.md` | 详细需求和验收标准 |
| 架构文档 | `docs/architecture.md` | 架构决策记录 |
| 结构文档 | `docs/structure.md` | 项目结构和规范 |
| 开发指南 | `docs/development.md` | 本地开发、调试、发布 |
| API 文档 | 代码注释 | 使用 TSDoc/Rustdoc |
| README | `README.md` | 项目简介、快速开始 |

### 代码注释规范

**TypeScript (TSDoc)**
```typescript
/**
 * 发送消息到 AI 模型
 * @param content - 消息内容
 * @param options - 可选配置
 * @returns 模型响应的异步生成器
 */
async function sendMessage(
  content: string,
  options?: SendMessageOptions
): Promise<AsyncGenerator<StreamEvent>> {
  // ...
}
```

**Rust (Rustdoc)**
```rust
/// 读取工作区内的文件内容
///
/// # Arguments
/// * `path` - 相对于工作区的文件路径
/// * `workspace` - 工作区根路径
///
/// # Returns
/// 文件内容或错误
///
/// # Errors
/// - `PathOutsideWorkspace`: 路径在工作区外
/// - `FileNotFound`: 文件不存在
pub fn read_file(path: &Path, workspace: &Path) -> Result<String, FileError> {
    // ...
}
```

---

## Configuration Files

| 文件 | 用途 |
|------|------|
| `package.json` | Node.js 依赖和脚本 |
| `pnpm-lock.yaml` | 依赖锁定 |
| `tsconfig.json` | TypeScript 配置 |
| `vite.config.ts` | Vite 构建配置 |
| `tailwind.config.js` | Tailwind CSS 配置 |
| `postcss.config.js` | PostCSS 配置 |
| `.eslintrc.cjs` | ESLint 规则 |
| `.prettierrc` | Prettier 格式化 |
| `src-tauri/Cargo.toml` | Rust 依赖 |
| `src-tauri/tauri.conf.json` | Tauri 应用配置 |
| `src-tauri/capabilities/` | Tauri 权限配置 |
