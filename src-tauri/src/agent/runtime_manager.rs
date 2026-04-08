use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::Mutex;

use crate::agent::runtime::{AgentRuntime, CancellationFlag};
use crate::providers::provider_trait::{ChatMessage, ModelProvider};
use crate::tools::registry::ToolRegistry;
use crate::state::AppState;

/// Runtime manager maintains active agent runtimes per conversation
pub struct RuntimeManager {
    runtimes: Mutex<HashMap<String, Arc<Mutex<AgentRuntime>>>>,
    cancellation_flags: Mutex<HashMap<String, Arc<CancellationFlag>>>,
    tool_registry: Arc<ToolRegistry>,
}

impl RuntimeManager {
    pub fn new(tool_registry: Arc<ToolRegistry>) -> Self {
        Self {
            runtimes: Mutex::new(HashMap::new()),
            cancellation_flags: Mutex::new(HashMap::new()),
            tool_registry,
        }
    }

    /// Get or create an agent runtime for the given conversation
    pub async fn get_or_create_runtime(
        &self,
        conversation_id: &str,
        provider: Box<dyn ModelProvider>,
        audit_logger: Arc<crate::security::audit_log::AuditLogger>,
        mcp_manager: &crate::mcp::manager::McpManager,
    ) -> Result<Arc<Mutex<AgentRuntime>>> {
        let mut runtimes = self.runtimes.lock().await;
        
        if let Some(runtime) = runtimes.get(conversation_id) {
            return Ok(runtime.clone());
        }

        // Create new runtime instance
        let mut runtime = AgentRuntime::new(
            "You are a helpful coding assistant. You can read files, write files, and execute commands in the user's workspace."
        );
        
        runtime.set_provider(provider);
        
        // Register tools from centralized registry
        runtime.load_tools_from_registry(&self.tool_registry, audit_logger)?;
        
        // Load MCP tools
        runtime.load_mcp_tools(mcp_manager).await?;

        let runtime_arc = Arc::new(Mutex::new(runtime));
        runtimes.insert(conversation_id.to_string(), runtime_arc.clone());
        
        Ok(runtime_arc)
    }

    /// Get an existing runtime (return None if not exists)
    pub async fn get_runtime(&self, conversation_id: &str) -> Option<Arc<Mutex<AgentRuntime>>> {
        let runtimes = self.runtimes.lock().await;
        runtimes.get(conversation_id).cloned()
    }

    /// Register cancellation flag for conversation
    pub async fn register_cancellation(&self, conversation_id: &str) -> Arc<CancellationFlag> {
        let mut flags = self.cancellation_flags.lock().await;
        let flag = Arc::new(CancellationFlag::new());
        flags.insert(conversation_id.to_string(), flag.clone());
        flag
    }

    /// Cancel active turn for conversation
    pub async fn cancel_turn(&self, conversation_id: &str) -> bool {
        let flags = self.cancellation_flags.lock().await;
        if let Some(flag) = flags.get(conversation_id) {
            flag.cancel();
            true
        } else {
            false
        }
    }

    /// Unregister cancellation flag after turn completes
    pub async fn unregister_cancellation(&self, conversation_id: &str) {
        let mut flags = self.cancellation_flags.lock().await;
        flags.remove(conversation_id);
    }

    /// Remove runtime for conversation (when session is deleted)
    pub async fn remove_runtime(&self, conversation_id: &str) {
        let mut runtimes = self.runtimes.lock().await;
        runtimes.remove(conversation_id);
        
        let mut flags = self.cancellation_flags.lock().await;
        flags.remove(conversation_id);
    }

    /// Execute a conversation turn
    pub async fn run_turn(
        &self,
        conversation_id: &str,
        messages: Vec<ChatMessage>,
        app_handle: &tauri::AppHandle,
        state: &AppState,
    ) -> Result<()> {
        // Get or create runtime
        let provider = {
            let provider_lock = state.model_provider.lock().unwrap();
            let Some(p) = provider_lock.as_ref() else {
                return Err(anyhow::anyhow!("No model provider configured"));
            };
            p.clone_box()
        };

        let runtime = self.get_or_create_runtime(
            conversation_id,
            provider,
            state.audit_logger.clone(),
            &state.mcp_manager,
        ).await?;

        // Register cancellation
        let cancellation_flag = self.register_cancellation(conversation_id).await;

        let result = {
            let runtime_guard = runtime.lock().await;
            runtime_guard.run_turn(
                messages,
                app_handle,
                conversation_id,
                &cancellation_flag
            ).await
        };

        // Cleanup
        self.unregister_cancellation(conversation_id).await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => {
                let _ = app_handle.emit("agent_event", serde_json::json!({
                    "conversation_id": conversation_id,
                    "event": {
                        "type": "error",
                        "message": format!("Agent error: {}", e)
                    }
                }));
                Err(e)
            }
        }
    }
}
