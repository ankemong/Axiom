# Requirements Document - Axiom MVP

## Introduction

本文档定义 Axiom MVP（最小可行产品）的详细需求和验收标准。Axiom 是一款本地优先的桌面 AI 编程助手，核心价值是让 AI 能够直接操作本地文件系统和执行终端命令，同时保持用户对危险操作的完全控制。

## Alignment with Product Vision

根据 `docs/product.md` 定义的产品愿景，MVP 需求聚焦于：
- **本地优先**：所有数据存储在本地，核心功能不依赖网络（除模型 API 调用）
- **安全可控**：所有文件编辑和终端执行需要用户确认
- **透明可解释**：展示 AI 的操作计划和执行结果

---

## Requirements

### REQ-001: 工作区管理

**User Story:** 作为开发者，我想要打开本地项目文件夹，以便 AI 能够理解我的项目结构和上下文。

#### Acceptance Criteria

1. WHEN 用户点击"打开工作区"按钮 THEN 系统 SHALL 显示文件夹选择对话框
2. WHEN 用户选择一个文件夹 THEN 系统 SHALL 将该文件夹设为当前工作区
3. WHEN 工作区被打开 THEN 系统 SHALL 在侧边栏显示文件树结构
4. IF 工作区包含已知配置文件（package.json、Cargo.toml、pyproject.toml 等）THEN 系统 SHALL 识别并显示项目类型
5. WHEN 工作区已打开 THEN 系统 SHALL 在标题栏显示工作区路径
6. IF 用户尝试打开没有权限访问的文件夹 THEN 系统 SHALL 显示明确的错误信息

#### Functional Requirements

- 支持单工作区模式（MVP 不支持多工作区）
- 文件树支持展开/折叠目录
- 文件树支持滚动浏览大项目
- 记住最近打开的工作区列表（最多 10 个）

---

### REQ-002: 文件读取

**User Story:** 作为开发者，我想要 AI 能够读取工作区内的文件内容，以便 AI 能理解我的代码。

#### Acceptance Criteria

1. WHEN AI 请求读取文件 THEN 系统 SHALL 检查文件路径是否在工作区范围内
2. IF 文件路径在工作区内 THEN 系统 SHALL 读取文件内容并返回给 AI
3. IF 文件路径在工作区外 THEN 系统 SHALL 拒绝读取并返回错误
4. IF 文件不存在 THEN 系统 SHALL 返回"文件不存在"错误
5. IF 文件是二进制文件 THEN 系统 SHALL 返回"无法读取二进制文件"提示
6. WHEN 文件被读取 THEN 系统 SHALL 在审计日志中记录读取操作

#### Functional Requirements

- 支持文本文件读取（UTF-8、UTF-16、Latin-1 编码自动检测）
- 单文件读取大小限制：10MB（超过则提示用户）
- 支持读取多个文件（批量读取）
- 支持通过 glob 模式匹配文件

---

### REQ-003: 文件编辑

**User Story:** 作为开发者，我想要 AI 能够编辑我的文件，但我需要在执行前确认变更，以防止意外损坏代码。

#### Acceptance Criteria

1. WHEN AI 请求编辑文件 THEN 系统 SHALL 生成 diff 预览并显示给用户
2. WHEN 显示 diff 预览 THEN 系统 SHALL 用红色标记删除内容，绿色标记新增内容
3. WHEN 用户确认编辑 THEN 系统 SHALL 应用变更到文件
4. IF 用户拒绝编辑 THEN 系统 SHALL 取消操作并通知 AI
5. IF 文件在确认期间被外部修改 THEN 系统 SHALL 提示用户文件已变化，需重新生成
6. WHEN 文件编辑完成 THEN 系统 SHALL 在审计日志中记录编辑内容

#### Functional Requirements

- 支持完整文件替换和 patch 模式
- 支持 unified diff 格式预览
- 编辑确认对话框支持展开查看完整 diff
- 提供编辑历史记录（最近 100 次）

---

### REQ-004: 终端执行

**User Story:** 作为开发者，我想要 AI 能够执行终端命令，但我需要在执行危险命令前确认，以保护系统安全。

#### Acceptance Criteria

1. WHEN AI 请求执行命令 THEN 系统 SHALL 判断命令是否为危险命令
2. IF 命令被判定为危险命令 THEN 系统 SHALL 显示确认对话框，列出命令内容和风险说明
3. IF 命令不是危险命令 THEN 系统 SHALL 直接执行
4. WHEN 命令开始执行 THEN 系统 SHALL 实时显示 stdout 和 stderr 输出
5. WHEN 命令执行完成 THEN 系统 SHALL 显示退出码
6. IF 命令执行超时 THEN 系统 SHALL 终止进程并提示超时
7. WHEN 用户点击取消按钮 THEN 系统 SHALL 立即终止正在运行的命令
8. WHEN 命令执行完成 THEN 系统 SHALL 在审计日志中记录命令和输出

#### 危险命令判定规则

以下命令类型需要确认：
- 文件删除：`rm`、`del`、`rmdir`、`rd`
- 文件系统格式化：`format`、`mkfs`
- 系统配置修改：`reg add`、`defaults write`
- 网络相关：`ipconfig`、`ifconfig`（仅 Windows 需要）
- 包管理器安装/卸载：`npm install -g`、`pip install`、`cargo install`
- Git 操作：`git push --force`、`git reset --hard`
- 任意以 sudo/admin 运行的命令

#### Functional Requirements

- 默认工作目录为当前工作区根目录
- 支持设置命令超时时间（默认 5 分钟）
- 支持环境变量配置
- 支持 shell 内置命令（cd、export 等）
- 输出缓冲：实时流式显示，支持暂停滚动

---

### REQ-005: 智能对话

**User Story:** 作为开发者，我想要通过自然语言与 AI 交流，以便快速获取编程帮助和执行任务。

#### Acceptance Criteria

1. WHEN 用户输入消息并发送 THEN 系统 SHALL 将消息发送给 AI 模型
2. WHEN AI 响应开始返回 THEN 系统 SHALL 流式显示响应内容
3. WHEN AI 响应包含代码块 THEN 系统 SHALL 语法高亮显示
4. WHEN AI 响应包含 Markdown 格式 THEN 系统 SHALL 正确渲染
5. IF AI 响应中包含工具调用请求 THEN 系统 SHALL 执行相应工具并在对话中显示执行结果
6. WHEN 用户滚动到历史消息 THEN 新消息到达时 SHALL 保持当前位置（不自动滚动）
7. WHEN 用户在底部时新消息到达 THEN 系统 SHALL 自动滚动到最新消息

#### Functional Requirements

- 支持多轮对话上下文（默认保留最近 50 轮）
- 支持清空当前会话
- 支持消息复制（右键菜单）
- 支持代码块一键复制按钮
- 支持消息重新生成（ regenerate）

---

### REQ-006: 会话持久化

**User Story:** 作为开发者，我想要我的会话在应用重启后仍然保留，以便继续之前的工作。

#### Acceptance Criteria

1. WHEN 用户发送或接收消息 THEN 系统 SHALL 自动保存会话到本地
2. WHEN 应用启动 THEN 系统 SHALL 加载最近的会话列表
3. WHEN 用户点击会话列表中的历史会话 THEN 系统 SHALL 恢复该会话的所有消息
4. IF 会话数据损坏 THEN 系统 SHALL 显示错误提示并提供创建新会话选项
5. WHEN 用户创建新会话 THEN 系统 SHALL 自动命名（基于时间或首个问题）

#### Functional Requirements

- 会话数据存储格式：SQLite 或 JSON 文件
- 每个会话包含：消息列表、工作区路径、创建时间、更新时间
- 支持会话重命名
- 支持会话删除（需确认）
- 会话自动保存间隔：每次消息变更后立即保存

---

### REQ-007: 操作确认机制

**User Story:** 作为开发者，我想要在 AI 执行敏感操作前进行确认，以便保持对系统的完全控制。

#### Acceptance Criteria

1. WHEN AI 请求文件编辑 THEN 系统 SHALL 显示确认对话框，包含文件路径、变更 diff 预览
2. WHEN AI 请求执行危险命令 THEN 系统 SHALL 显示确认对话框，包含完整命令、风险说明
3. IF 用户选择"全部接受"选项 THEN 系统 SHALL 在当前会话中记住该选择（同类型操作不再确认）
4. IF 用户选择"拒绝"THEN 系统 SHALL 取消操作并将拒绝信息返回给 AI
5. IF 用户关闭确认对话框（无选择）THEN 系统 SHALL 视为拒绝

#### 确认对话框设计

- 文件编辑确认：显示文件路径、变更摘要、展开的 diff 视图、接受/拒绝按钮
- 命令执行确认：显示完整命令、工作目录、风险等级、接受/拒绝按钮
- 批量操作：显示操作数量列表，支持逐个确认或批量接受

---

### REQ-008: 模型配置

**User Story:** 作为开发者，我想要配置 AI 模型的 API 密钥和参数，以便使用我选择的模型服务。

#### Acceptance Criteria

1. WHEN 用户首次启动应用 THEN 系统 SHALL 显示配置向导，引导设置 API 密钥
2. WHEN 用户输入 API 密钥 THEN 系统 SHALL 验证密钥有效性
3. IF API 密钥验证失败 THEN 系统 SHALL 显示错误信息并允许重试
4. WHEN 配置保存 THEN 系统 SHALL 安全存储 API 密钥（系统密钥链或加密存储）
5. WHEN 用户修改模型参数（temperature、max_tokens 等）THEN 系统 SHALL 在下次请求时生效

#### MVP 模型支持

- 首选模型提供商：Anthropic Claude（claude-sonnet-4-6）
- 备选模型提供商：OpenAI（gpt-4-turbo）
- 支持自定义 API 端点（用于企业部署）

---

## Non-Functional Requirements

### NFR-001: 性能要求

- **启动时间**：应用冷启动 < 3 秒
- **消息响应**：首字节响应时间 < 3 秒（取决于网络）
- **文件读取**：10MB 文件读取 < 1 秒
- **会话恢复**：恢复 100 条消息的会话 < 500ms
- **内存占用**：空闲状态 < 200MB，活跃状态 < 500MB

### NFR-002: 安全要求

- **API 密钥存储**：使用系统密钥链（Windows Credential Manager、macOS Keychain）
- **文件访问控制**：严格限制在工作区范围内，防止路径遍历攻击
- **命令执行沙箱**：禁止执行系统关键命令（如删除系统文件）
- **审计日志**：所有敏感操作必须记录，日志文件权限设为仅当前用户可读

### NFR-003: 可靠性要求

- **数据不丢失**：应用崩溃后会话数据可恢复
- **操作原子性**：文件编辑要么完全成功，要么完全失败
- **网络容错**：网络中断时显示错误，不丢失用户输入
- **日志轮转**：日志文件超过 100MB 自动轮转

### NFR-004: 可用性要求

- **界面语言**：支持中英文切换
- **快捷键**：支持常用操作快捷键（发送、新建会话、清空）
- **响应式布局**：窗口最小宽度 800px，最小高度 600px
- **高 DPI 支持**：正确处理 150%、200% 缩放

### NFR-005: 兼容性要求

- **操作系统**：Windows 10/11（MVP 首发），后续支持 macOS、Linux
- **架构**：x64（首发），后续支持 ARM64

---

## Risk Analysis

| 风险 | 影响 | 概率 | 缓解措施 |
|------|------|------|----------|
| 模型 API 不稳定 | 高 | 中 | 实现重试机制和错误提示，支持多提供商 |
| 文件编辑导致代码损坏 | 高 | 低 | 确认机制 + diff 预览 + 操作历史 |
| 终端命令执行危险操作 | 高 | 低 | 危险命令检测 + 确认机制 |
| 本地数据损坏 | 中 | 低 | 自动保存 + 数据备份机制 |
| 性能问题（大文件） | 中 | 中 | 文件大小限制 + 分块处理 |

---

## Traceability Matrix

| 需求 ID | 产品原则 | 验收标准数量 | 测试优先级 |
|---------|----------|--------------|------------|
| REQ-001 | 本地优先 | 6 | P0 |
| REQ-002 | 本地优先 | 6 | P0 |
| REQ-003 | 安全可控 | 6 | P0 |
| REQ-004 | 安全可控 | 8 | P0 |
| REQ-005 | 开发者友好 | 7 | P0 |
| REQ-006 | 本地优先 | 5 | P0 |
| REQ-007 | 安全可控 | 5 | P0 |
| REQ-008 | 开发者友好 | 5 | P1 |
