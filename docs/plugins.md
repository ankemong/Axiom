# Plugin & Extension Architecture - Axiom

本文档定义 Axiom 项目的插件系统和扩展边界，为未来多 Agent 能力和外部工具集成预留接口。

> **注意**: 这是 MVP 之后的设计任务，当前阶段仅定义接口，不实现具体功能。

---

## Extension Points

### 1. Tool Plugins

允许外部工具注册为 AI 可调用的工具。

```rust
/// Plugin tool definition
pub trait PluginTool: Send + Sync {
    /// Unique tool identifier
    fn name(&self) -> &str;

    /// Human-readable description for the AI
    fn description(&self) -> &str;

    /// JSON Schema for tool parameters
    fn parameters(&self) -> serde_json::Value;

    /// Risk level for confirmation flow
    fn risk_level(&self) -> RiskLevel;

    /// Execute the tool
    fn execute(&self, params: serde_json::Value) -> anyhow::Result<serde_json::Value>;
}
```

**Plugin Loading**: 从 `~/.axiom/plugins/` 目录加载动态库（`.dll`/`.so`/`.dylib`）或通过 MCP 协议连接。

### 2. MCP Server Integration

支持通过 Model Context Protocol 连接外部工具服务器。

```rust
/// MCP Server configuration
pub struct McpServerConfig {
    pub name: String,
    pub transport: McpTransport,
    pub timeout_ms: u64,
}

pub enum McpTransport {
    Stdio { command: String, args: Vec<String> },
    Sse { url: String },
    Http { url: String },
}
```

**MCP Tool Discovery**: 连接后自动发现可用工具，注册到 Tool Registry。

### 3. Agent Plugins

允许定义自定义 Agent 行为（如代码审查、测试生成、文档生成）。

```rust
/// Agent plugin interface
pub trait AgentPlugin: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;

    /// Trigger conditions (when to suggest this agent)
    fn triggers(&self) -> Vec<String>;

    /// Execute the agent's workflow
    async fn run(&self, context: AgentContext) -> anyhow::Result<AgentResult>;
}
```

### 4. Theme & UI Extensions

未来支持自定义主题和 UI 布局插件。

---

## Plugin Lifecycle

```
Discovery → Validation → Loading → Registration → Execution → Unloading
```

1. **Discovery**: 扫描插件目录或 MCP 配置
2. **Validation**: 验证插件签名和兼容性
3. **Loading**: 加载动态库或建立 MCP 连接
4. **Registration**: 注册工具/Agent 到运行时
5. **Execution**: 按需调用
6. **Unloading**: 清理资源

---

## Security Model for Plugins

| 层级     | 措施                   |
| -------- | ---------------------- |
| 加载时   | 签名验证、沙箱检查     |
| 运行时   | 权限隔离、资源限制     |
| 工具调用 | 风险等级评估、用户确认 |
| 网络     | MCP 连接白名单         |

---

## Multi-Agent Collaboration Framework

### Agent Roles

| 角色           | 职责           | 触发条件         |
| -------------- | -------------- | ---------------- |
| **Coder**      | 编写和修改代码 | 用户请求代码变更 |
| **Reviewer**   | 代码审查和建议 | 代码变更完成后   |
| **Tester**     | 生成和运行测试 | 功能实现后       |
| **Researcher** | 文档搜索和分析 | 需要了解外部库时 |
| **Planner**    | 任务分解和规划 | 复杂多步骤任务   |

### Collaboration Protocol

```
User Request → Planner (decompose) → Coder (implement) → Reviewer (review) → Tester (verify) → User
```

每个 Agent 通过共享上下文（会话状态、文件系统快照）协作，结果通过消息流传递。

---

## Future Considerations

1. **Plugin Marketplace**: 社区插件分享和安装
2. **Agent Orchestration**: 多 Agent 并行执行
3. **Custom Workflows**: 用户自定义 Agent 工作流
4. **External API Integration**: 通过 MCP 连接外部服务（GitHub, Jira, etc.）
5. **Skill System**: 可复用的 Agent 技能包
