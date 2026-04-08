use std::sync::Arc;
use std::sync::Mutex;

use rusqlite::Connection;
use tokio::sync::RwLock;

use crate::agent::{CancellationRegistry, RuntimeManager};
use crate::git::GitManager;
use crate::mcp::manager::McpManager;
use crate::mobile_preview::runtime::PreviewManager;
use crate::packages::PackageManager;
use crate::preview::PreviewOrchestrator;
use crate::providers::provider_trait::ModelProvider;
use crate::pty::session::TerminalManager;
use crate::security::audit_log::AuditLogger;
use crate::tools::registry::ToolRegistry;

/// Shared application state accessible by all Tauri commands.
///
/// SQLite connections are not `Send`, so we wrap in a `Mutex` and
/// only access from the main thread (which Tauri commands do).
pub struct AppState {
    /// SQLite database connection
    pub db: Mutex<Connection>,
    /// Tool registry with all registered tools
    pub tool_registry: Arc<ToolRegistry>,
    /// Runtime manager for agent sessions
    pub runtime_manager: Mutex<Option<Arc<RuntimeManager>>>,
    /// Audit logger for security tracking (Arc for sharing with tool closures)
    pub audit_logger: Arc<AuditLogger>,
    /// Mobile preview session manager (legacy, use preview_orchestrator for new code)
    pub preview_manager: Mutex<PreviewManager>,
    /// Preview orchestrator for multi-platform preview support
    pub preview_orchestrator: Arc<RwLock<PreviewOrchestrator>>,
    /// Package manager for skills, prompts, agents, hooks, integrations
    pub package_manager: PackageManager,
    /// Current model provider instance
    pub model_provider: Mutex<Option<Box<dyn ModelProvider + Send + Sync>>>,
    /// MCP manager for managing MCP servers
    pub mcp_manager: McpManager,
    /// Cancellation registry for agent conversation turns
    #[deprecated(note = "Use RuntimeManager instead")]
    pub cancellation_registry: CancellationRegistry,
    /// Interactive PTY terminal session manager
    pub terminal_manager: TerminalManager,
    /// Git manager for Git operations (wrapped in Mutex for Thread safety)
    pub git_manager: Mutex<GitManager>,
}
