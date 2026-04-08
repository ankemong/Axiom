# Development Guide - Axiom

本文档提供 Axiom 项目的本地开发、调试、测试和发布指南。

---

## Prerequisites

### 必需软件

| 软件 | 版本 | 说明 |
|------|------|------|
| Node.js | 18+ | JavaScript 运行时 |
| pnpm | 8+ | 包管理器 |
| Rust | 1.70+ | Rust 工具链 |
| VS Code | 推荐 | 开发 IDE |

### 平台特定要求

**Windows**
- Visual Studio Build Tools (C++ 工作负载)
- WebView2 (Windows 10/11 已预装)

**macOS**（未来支持）
- Xcode Command Line Tools

**Linux**（未来支持）
- webkit2gtk-4.0
- build-essential

---

## Quick Start

### 1. 克隆项目

```bash
git clone https://github.com/your-org/axiom.git
cd axiom
```

### 2. 安装依赖

```bash
# 安装前端依赖
pnpm install

# Rust 依赖会在构建时自动安装
```

### 3. 启动开发服务器

```bash
pnpm tauri dev
```

这将同时启动：
- Vite 开发服务器（热重载前端）
- Tauri 开发模式（监听 Rust 文件变更）

---

## Project Scripts

```bash
# 开发
pnpm dev              # 仅启动 Vite 开发服务器
pnpm tauri dev        # 启动完整 Tauri 开发环境

# 构建
pnpm build            # 构建前端
pnpm tauri build      # 构建完整应用（生成安装包）

# 测试
pnpm test             # 运行单元测试
pnpm test:e2e         # 运行 E2E 测试
pnpm test:all         # 运行所有测试

# 代码质量
pnpm lint             # ESLint 检查
pnpm lint:fix         # ESLint 自动修复
pnpm format           # Prettier 格式化
pnpm typecheck        # TypeScript 类型检查

# Rust
pnpm cargo:check      # Rust 检查
pnpm cargo:test       # Rust 单元测试
pnpm cargo:clippy     # Rust lint
```

---

## Development Workflow

### 前端开发

1. **启动 Vite 开发服务器**
   ```bash
   pnpm dev
   ```
   访问 `http://localhost:5173` 查看前端（无 Tauri 功能）

2. **组件开发**
   - 使用 Storybook 隔离开发组件（如果配置）
   - 热重载自动刷新

3. **状态调试**
   - 使用 React DevTools 检查组件树
   - 使用 Zustand DevTools 检查状态

### 后端开发

1. **Rust 开发**
   - 修改 `src-tauri/src/` 下的 Rust 代码
   - 使用 `pnpm tauri dev` 自动重新编译

2. **调试 Rust**
   ```bash
   # 在 Rust 代码中添加日志
   println!("Debug: {:?}", value);

   # 或使用 log crate
   log::debug!("Debug info: {}", info);
   ```

3. **数据库调试**
   - SQLite 数据库位置：`%APPDATA%/axiom/axiom.db`
   - 使用 DB Browser for SQLite 查看

### IPC 调试

在开发模式下，可以通过浏览器 DevTools 查看 IPC 调用：

```typescript
// 在前端代码中添加日志
console.log('[IPC] Calling:', command, args);
const result = await invoke(command, args);
console.log('[IPC] Result:', result);
```

---

## Architecture Overview

```
┌──────────────────────────────────────────────────────────────┐
│                       Axiom Desktop App                      │
├──────────────────────────────────────────────────────────────┤
│  Renderer Process (Web)                                      │
│  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌──────────┐ │
│  │   React    │ │  Zustand   │ │  Services  │ │   Types  │ │
│  │ Components │ │   Stores   │ │    IPC     │ │          │ │
│  └─────┬──────┘ └─────┬──────┘ └─────┬──────┘ └──────────┘ │
└────────┼────────────────┼────────────────┼──────────────────┘
         │                │                │
         │    @tauri-apps/api (IPC)        │
         │                                   │
┌────────▼────────────────────────────────────▼────────────────┐
│  Main Process (Rust)                                         │
│  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌──────────┐ │
│  │  Commands  │ │   Tools    │ │  Security  │ │    DB    │ │
│  │            │ │  Registry  │ │   Layer    │ │  SQLite  │ │
│  └────────────┘ └────────────┘ └────────────┘ └──────────┘ │
│  ┌────────────┐ ┌────────────┐                              │
│  │    PTY     │ │  Providers │                              │
│  │  Terminal  │ │ (AI API)   │                              │
│  └────────────┘ └────────────┘                              │
└──────────────────────────────────────────────────────────────┘
```

---

## Testing

### 单元测试

**TypeScript**
```bash
# 运行所有 TS 单元测试
pnpm test

# 运行特定测试文件
pnpm test -- MessageList.test.tsx

# 监听模式
pnpm test -- --watch
```

**Rust**
```bash
# 运行所有 Rust 单元测试
cd src-tauri && cargo test

# 运行特定测试
cargo test test_read_file
```

### 集成测试

```bash
# 运行 IPC 集成测试
pnpm test:integration
```

### E2E 测试

```bash
# 需要 Tauri 应用在运行
pnpm tauri dev &

# 运行 E2E 测试
pnpm test:e2e

# 或使用 Playwright 直接运行
npx playwright test --project=chromium
```

### 测试覆盖率

```bash
# TypeScript 覆盖率
pnpm test:coverage

# Rust 覆盖率
cd src-tauri && cargo tarpaulin --out Html
```

---

## Debugging

### 前端调试

1. **React DevTools**
   - 安装浏览器扩展
   - 在 DevTools 中查看组件树和 Props

2. **状态调试**
   ```typescript
   // 在 Store 中启用 devtools
   export const useSessionStore = create(
     devtools(sessionSlice, { name: 'session' })
   );
   ```

3. **控制台日志**
   - 使用 `console.log`、`console.warn`、`console.error`
   - 区分日志级别便于过滤

### 后端调试

1. **日志输出**
   ```rust
   // 使用 println! 快速调试
   println!("Debug: {:?}", value);

   // 使用 log crate（更正式）
   use log::{debug, info, warn, error};
   debug!("Debug message");
   ```

2. **Rust 调试器**
   - VS Code: 安装 `rust-analyzer` 和 `CodeLLDB`
   - 设置断点，使用 "Debug" 配置启动

3. **错误追踪**
   ```rust
   // 使用 anyhow 获取详细错误堆栈
   use anyhow::{Context, Result};

   fn read_config() -> Result<Config> {
       let content = std::fs::read_to_string("config.json")
           .context("Failed to read config file")?;
       // ...
   }
   ```

### IPC 问题排查

1. **检查命令是否注册**
   ```rust
   // src-tauri/src/lib.rs
   fn main() {
       tauri::Builder::default()
           .invoke_handler(tauri::generate_handler![
               commands::read_file,
               commands::execute_command,
               // 确保命令已注册
           ])
           .run(tauri::generate_context!())
           .expect("error while running tauri application");
   }
   ```

2. **检查权限配置**
   ```json
   // src-tauri/capabilities/default.json
   {
     "identifier": "default",
     "description": "Default permissions",
     "permissions": [
       "core:default",
       "shell:allow-execute",
       // 确保所需权限已声明
     ]
   }
   ```

---

## Configuration

### 环境变量

创建 `.env.local` 文件：

```bash
# API Keys (不要提交到 git)
VITE_ANTHROPIC_API_KEY=your_key_here
VITE_OPENAI_API_KEY=your_key_here

# 开发配置
VITE_API_ENDPOINT=http://localhost:8080
```

### Tauri 配置

编辑 `src-tauri/tauri.conf.json`：

```json
{
  "build": {
    "beforeBuildCommand": "pnpm build",
    "beforeDevCommand": "pnpm dev",
    "devPath": "http://localhost:5173",
    "distDir": "../dist"
  },
  "package": {
    "productName": "Axiom",
    "version": "0.1.0"
  },
  "tauri": {
    "allowlist": {
      // 权限配置
    },
    "windows": [
      {
        "title": "Axiom",
        "width": 1200,
        "height": 800,
        "minWidth": 800,
        "minHeight": 600
      }
    ]
  }
}
```

---

## Release Process

### 版本管理

遵循语义化版本（SemVer）：
- `MAJOR.MINOR.PATCH`
- 例如：`0.1.0` → `0.2.0`（新功能）→ `0.2.1`（修复）

### 构建发布版本

```bash
# 更新版本号
npm version patch  # 或 minor / major

# 构建所有平台（当前仅 Windows）
pnpm tauri build

# 输出位置
# src-tauri/target/release/bundle/msi/Axiom_0.1.0_x64.msi
```

### 发布检查清单

- [ ] 所有测试通过 (`pnpm test:all`)
- [ ] 类型检查通过 (`pnpm typecheck`)
- [ ] Lint 检查通过 (`pnpm lint`)
- [ ] 更新 CHANGELOG.md
- [ ] 更新版本号
- [ ] 构建发布版本
- [ ] 在测试环境验证
- [ ] 创建 Git Tag
- [ ] 上传安装包到 Release

---

## Troubleshooting

### 常见问题

**Q: `pnpm tauri dev` 启动失败**

检查 Rust 工具链：
```bash
rustc --version
cargo --version
```

确保安装了正确目标：
```bash
rustup target add x86_64-pc-windows-msvc
```

**Q: 前端无法调用 Tauri 命令**

检查：
1. 命令是否在 `invoke_handler` 中注册
2. 权限是否在 `capabilities` 中声明
3. 前端是否使用正确的 `@tauri-apps/api` 版本

**Q: 数据库文件损坏**

恢复步骤：
1. 关闭应用
2. 备份 `%APPDATA%/axiom/axiom.db`
3. 删除损坏的数据库文件
4. 重启应用（会创建新数据库）

**Q: WebView2 相关错误**

在 Windows 上确保 WebView2 已安装：
- Windows 11 已预装
- Windows 10 可能需要手动安装：https://developer.microsoft.com/en-us/microsoft-edge/webview2/

---

## Resources

- [Tauri 文档](https://tauri.app/v1/guides/)
- [React 文档](https://react.dev/)
- [Zustand 文档](https://docs.pmnd.rs/zustand/getting-started/introduction)
- [Tailwind CSS 文档](https://tailwindcss.com/docs)
- [shadcn/ui 文档](https://ui.shadcn.com/)
- [Rust 文档](https://doc.rust-lang.org/)
