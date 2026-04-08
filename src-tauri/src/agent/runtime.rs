use anyhow::{Context, Result};
use futures::StreamExt;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::Mutex;

use crate::agent::protocol::{AgentEvent, AgentEventPayload, UsageInfo};
use crate::providers::provider_trait::{
    ChatMessage, ChatRequest, ChatStreamEvent, ModelProvider, ToolDefinition,
};
use crate::tools::registry::ToolRegistry;
use crate::security::audit_log::AuditLogger;
use crate::mcp::manager::McpManager;
use crate::mcp::protocol::{McpToolCallRequest, Content};

/// Tool execution function signature (synchronous)
pub type ToolExecutor = Arc<
    dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value>
        + Send
        + Sync,
>;

/// Async tool execution function signature (for MCP tools)
pub type AsyncToolExecutor = Arc<
    dyn Fn(&str, &serde_json::Value) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<serde_json::Value>> + Send>>
        + Send
        + Sync,
>;

/// Cancellation token for a conversation turn
pub struct CancellationFlag {
    cancelled: AtomicBool,
}

impl CancellationFlag {
    pub fn new() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// Global cancellation registry keyed by conversation_id
pub struct CancellationRegistry {
    flags: Mutex<HashMap<String, Arc<CancellationFlag>>>,
}

impl CancellationRegistry {
    pub fn new() -> Self {
        Self {
            flags: Mutex::new(HashMap::new()),
        }
    }

    pub async fn register(&self, conversation_id: &str) -> Arc<CancellationFlag> {
        let mut flags = self.flags.lock().await;
        let flag = Arc::new(CancellationFlag::new());
        flags.insert(conversation_id.to_string(), flag.clone());
        flag
    }

    pub async fn cancel(&self, conversation_id: &str) -> bool {
        let flags = self.flags.lock().await;
        if let Some(flag) = flags.get(conversation_id) {
            flag.cancel();
            true
        } else {
            false
        }
    }

    pub async fn unregister(&self, conversation_id: &str) {
        let mut flags = self.flags.lock().await;
        flags.remove(conversation_id);
    }
}

/// Source of a tool (built-in or MCP)
#[derive(Debug, Clone)]
pub enum ToolSource {
    BuiltIn,
    Mcp { server_id: String, server_name: String },
}

/// Tool entry with source information
pub struct ToolEntry {
    pub name: String,
    pub definition: ToolDefinition,
    pub source: ToolSource,
    pub sync_executor: Option<ToolExecutor>,
    pub async_executor: Option<AsyncToolExecutor>,
}

/// Agent runtime - manages the conversation loop
pub struct AgentRuntime {
    provider: Option<Box<dyn ModelProvider>>,
    tools: HashMap<String, ToolEntry>,
    system_prompt: String,
    max_tool_iterations: usize,
}

impl AgentRuntime {
    pub fn new(system_prompt: &str) -> Self {
        Self {
            provider: None,
            tools: HashMap::new(),
            system_prompt: system_prompt.to_string(),
            max_tool_iterations: 10,
        }
    }

    /// Set the model provider
    pub fn set_provider(&mut self, provider: Box<dyn ModelProvider>) {
        self.provider = Some(provider);
    }

    /// Register a synchronous tool (built-in)
    pub fn register_tool(&mut self, name: &str, executor: ToolExecutor, definition: ToolDefinition) {
        self.tools.insert(name.to_string(), ToolEntry {
            name: name.to_string(),
            definition,
            source: ToolSource::BuiltIn,
            sync_executor: Some(executor),
            async_executor: None,
        });
    }

    /// Register an async tool (MCP)
    pub fn register_async_tool(
        &mut self,
        name: &str,
        executor: AsyncToolExecutor,
        definition: ToolDefinition,
        server_id: String,
        server_name: String,
    ) {
        self.tools.insert(name.to_string(), ToolEntry {
            name: name.to_string(),
            definition,
            source: ToolSource::Mcp { server_id, server_name },
            sync_executor: None,
            async_executor: Some(executor),
        });
    }

    /// Load all tools from centralized registry
    pub fn load_tools_from_registry(
        &mut self,
        registry: &ToolRegistry,
        audit_logger: Arc<AuditLogger>
    ) -> Result<()> {
        // Register tool definitions
        for (name, def) in registry.get_definitions() {
            self.tools.insert(name.clone(), ToolEntry {
                name: name.clone(),
                definition: def,
                source: ToolSource::BuiltIn,
                sync_executor: None,
                async_executor: None,
            });
        }

        // Register executors with audit logging
        for (name, executor) in registry.get_executors(audit_logger) {
            if let Some(entry) = self.tools.get_mut(&name) {
                entry.sync_executor = Some(executor);
            }
        }

        Ok(())
    }

    /// Load MCP tools from the MCP manager
    pub async fn load_mcp_tools(&mut self, mcp_manager: &McpManager) -> Result<()> {
        let mcp_tools = mcp_manager.list_all_tools().await;
        
        for mcp_tool in mcp_tools {
            let tool_name = format!("mcp_{}", mcp_tool.tool.name);
            let server_id = mcp_tool.server_id.clone();
            let server_name = mcp_tool.server_name.clone();
            
            // Convert MCP tool definition to our ToolDefinition format
            let definition = ToolDefinition {
                tool_type: "function".to_string(),
                function: crate::providers::provider_trait::FunctionDefinition {
                    name: tool_name.clone(),
                    description: mcp_tool.tool.description,
                    parameters: mcp_tool.tool.inputSchema,
                },
            };

            // Create async executor that calls the MCP tool
            let mcp_manager_clone = mcp_manager.clone();
            let server_id_clone = server_id.clone();
            let tool_name_for_closure = mcp_tool.tool.name.clone();
            
            let executor: AsyncToolExecutor = Arc::new(move |_name: &str, input: &serde_json::Value| {
                let mcp = mcp_manager_clone.clone();
                let sid = server_id_clone.clone();
                let tn = tool_name_for_closure.clone();
                let args = input.clone();
                
                Box::pin(async move {
                    let request = McpToolCallRequest {
                        server_id: sid,
                        tool_name: tn,
                        arguments: args,
                    };
                    
                    let result = mcp.call_tool(request).await
                        .map_err(|e| anyhow::anyhow!("MCP tool call failed: {}", e))?;
                    
                    // Convert content to JSON
                    let output = result.content.iter()
                        .map(|c| match c {
                            Content::Text { text } => text.clone(),
                            _ => "[non-text content]".to_string(),
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    
                    Ok(serde_json::json!({ "output": output, "is_error": result.is_error }))
                })
            });

            self.register_async_tool(&tool_name, executor, definition, server_id, server_name);
        }

        Ok(())
    }

    /// Get all tool definitions for the provider
    pub fn get_tool_definitions(&self) -> Vec<ToolDefinition> {
        self.tools.values().map(|entry| entry.definition.clone()).collect()
    }

    /// Emit an event to the frontend using the versioned protocol
    fn emit_event(
        &self,
        app_handle: &tauri::AppHandle,
        conversation_id: &str,
        event: AgentEvent,
    ) {
        let payload = AgentEventPayload::new(conversation_id.to_string(), event);
        let _ = app_handle.emit("agent_event", payload);
    }

    /// Run a conversation turn: send messages to model, execute tool calls, repeat
    pub async fn run_turn(
        &self,
        messages: Vec<ChatMessage>,
        app_handle: &tauri::AppHandle,
        conversation_id: &str,
        cancellation_flag: &CancellationFlag,
    ) -> Result<bool> {
        let provider = self.provider.as_ref()
            .context("No model provider configured")?;

        let mut current_messages = messages;
        let mut iteration = 0;
        let tool_definitions = self.get_tool_definitions();

        loop {
            // Check cancellation before each iteration
            if cancellation_flag.is_cancelled() {
                self.emit_event(app_handle, conversation_id, AgentEvent::TurnCancelled);
                return Ok(false);
            }

            iteration += 1;
            if iteration > self.max_tool_iterations {
                self.emit_event(
                    app_handle,
                    conversation_id,
                    AgentEvent::Error {
                        message: "Maximum tool iterations reached".to_string(),
                    },
                );
                break;
            }

            // Build request with tool definitions
            let request = ChatRequest {
                messages: current_messages.clone(),
                system: Some(self.system_prompt.clone()),
                temperature: Some(0.7),
                max_tokens: Some(4096),
                tools: if tool_definitions.is_empty() {
                    None
                } else {
                    Some(tool_definitions.clone())
                },
            };

            // Stream response
            let mut stream = provider.chat(request).await
                .context("Failed to get model response")?;

            let mut text_content = String::new();
            let mut tool_calls: Vec<(String, String, serde_json::Value)> = Vec::new();

            // Process stream with cancellation checks
            while let Some(event) = stream.next().await {
                // Check cancellation between stream events
                if cancellation_flag.is_cancelled() {
                    self.emit_event(app_handle, conversation_id, AgentEvent::TurnCancelled);
                    return Ok(false);
                }

                match event {
                    Ok(ChatStreamEvent::ContentDelta { delta }) => {
                        text_content.push_str(&delta);
                        self.emit_event(
                            app_handle,
                            conversation_id,
                            AgentEvent::TextDelta { delta },
                        );
                    }
                    Ok(ChatStreamEvent::ContentEnd) => {
                        // End of text content
                    }
                    Ok(ChatStreamEvent::ToolUse { tool }) => {
                        let id = tool.get("id").and_then(|v| v.as_str())
                            .unwrap_or("").to_string();
                        let name = tool.get("name").and_then(|v| v.as_str())
                            .unwrap_or("").to_string();
                        let input = tool.get("input").cloned()
                            .unwrap_or(serde_json::json!({}));

                        tool_calls.push((id.clone(), name.clone(), input.clone()));

                        self.emit_event(
                            app_handle,
                            conversation_id,
                            AgentEvent::ToolUse { id, name, input },
                        );
                    }
                    Ok(ChatStreamEvent::Done { usage }) => {
                        if !text_content.is_empty() {
                            // Add assistant message
                            current_messages.push(ChatMessage::assistant(&text_content));
                        }
                        self.emit_event(
                            app_handle,
                            conversation_id,
                            AgentEvent::TurnComplete {
                                model: provider.name().to_string(),
                                usage: Some(UsageInfo {
                                    input_tokens: usage.input_tokens,
                                    output_tokens: usage.output_tokens,
                                }),
                            },
                        );
                    }
                    Ok(ChatStreamEvent::Error { error }) => {
                        self.emit_event(
                            app_handle,
                            conversation_id,
                            AgentEvent::Error { message: error },
                        );
                        break;
                    }
                    _ => {}
                }
            }

            // If no tool calls, we're done
            if tool_calls.is_empty() {
                break;
            }

            // Execute tool calls
            for (id, name, input) in &tool_calls {
                // Check cancellation before each tool execution
                if cancellation_flag.is_cancelled() {
                    self.emit_event(app_handle, conversation_id, AgentEvent::TurnCancelled);
                    return Ok(false);
                }

                let result = self.execute_tool(name, input).await;
                let output_str = match &result {
                    Ok(val) => val.to_string(),
                    Err(e) => e.to_string(),
                };
                let success = result.is_ok();

                self.emit_event(
                    app_handle,
                    conversation_id,
                    AgentEvent::ToolResult {
                        id: id.clone(),
                        output: output_str.clone(),
                        success,
                    },
                );

                // Add tool result as a structured tool message for the model
                current_messages.push(ChatMessage::tool_result(id, name, &output_str));
            }
        }

        Ok(true)
    }

    /// Execute a registered tool (sync or async)
    async fn execute_tool(
        &self,
        name: &str,
        input: &serde_json::Value,
    ) -> Result<serde_json::Value> {
        let entry = self.tools.get(name)
            .context(format!("Unknown tool: {}", name))?;

        // Try async executor first (MCP tools)
        if let Some(ref executor) = entry.async_executor {
            return executor(name, input).await;
        }

        // Fall back to sync executor (built-in tools)
        if let Some(ref executor) = entry.sync_executor {
            return executor(name, input);
        }

        Err(anyhow::anyhow!("Tool {} has no executor registered", name))
    }
}
