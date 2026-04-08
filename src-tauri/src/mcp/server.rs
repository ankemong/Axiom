use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::mcp::protocol::McpTool;
use crate::mcp::transport::McpClient;

/// MCP Server State
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpServerState {
    Stopped,
    Starting,
    Running,
    Error,
}

/// MCP Server Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub id: String,
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub enabled: bool,
    pub timeout_seconds: u64,
    pub risk_level: RiskLevel,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: "New MCP Server".to_string(),
            command: String::new(),
            args: vec![],
            env: HashMap::new(),
            enabled: true,
            timeout_seconds: 30,
            risk_level: RiskLevel::Medium,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

/// MCP Server instance - id/name are immutable Arc<String> for safe sync access
pub struct McpServer {
    pub id: Arc<String>,
    pub name: Arc<String>,
    pub config: Arc<Mutex<McpServerConfig>>,
    pub state: Arc<Mutex<McpServerState>>,
    pub tools: Arc<Mutex<Vec<McpTool>>>,
    pub last_error: Arc<Mutex<Option<String>>>,
    pub client: Arc<Mutex<Option<McpClient>>>,
}

impl McpServer {
    pub fn new(config: McpServerConfig) -> Self {
        let id = Arc::new(config.id.clone());
        let name = Arc::new(config.name.clone());
        Self {
            id,
            name,
            config: Arc::new(Mutex::new(config)),
            state: Arc::new(Mutex::new(McpServerState::Stopped)),
            tools: Arc::new(Mutex::new(vec![])),
            last_error: Arc::new(Mutex::new(None)),
            client: Arc::new(Mutex::new(None)),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub async fn is_enabled(&self) -> bool {
        self.config.lock().await.enabled
    }

    pub async fn state(&self) -> McpServerState {
        *self.state.lock().await
    }

    pub async fn set_state(&self, state: McpServerState) {
        *self.state.lock().await = state;
    }

    pub async fn tools(&self) -> Vec<McpTool> {
        self.tools.lock().await.clone()
    }

    pub async fn set_tools(&self, tools: Vec<McpTool>) {
        *self.tools.lock().await = tools;
    }

    pub async fn last_error(&self) -> Option<String> {
        self.last_error.lock().await.clone()
    }

    pub async fn set_error(&self, error: String) {
        *self.last_error.lock().await = Some(error);
        self.set_state(McpServerState::Error).await;
    }

    pub async fn clear_error(&self) {
        *self.last_error.lock().await = None;
    }

    pub async fn set_enabled(&self, enabled: bool) {
        self.config.lock().await.enabled = enabled;
    }

    pub async fn timeout_seconds(&self) -> u64 {
        self.config.lock().await.timeout_seconds
    }

    pub async fn start(&self) -> Result<(), String> {
        let (command, args, env) = {
            let cfg = self.config.lock().await;
            if cfg.command.is_empty() {
                return Err("Server command is not configured".to_string());
            }
            (cfg.command.clone(), cfg.args.clone(), cfg.env.clone())
        };

        self.set_state(McpServerState::Starting).await;
        self.clear_error().await;

        let (mut client, _response_rx) = McpClient::new();

        match client.connect(&command, &args, &env).await {
            Ok(_init_response) => {
                match client.list_tools().await {
                    Ok(tools_response) => {
                        self.set_tools(tools_response.tools).await;
                    }
                    Err(e) => {
                        log::warn!("Failed to list tools from MCP server {}: {}", self.name, e);
                    }
                }

                *self.client.lock().await = Some(client);
                self.set_state(McpServerState::Running).await;
                log::info!("MCP server '{}' started successfully", self.name);
                Ok(())
            }
            Err(e) => {
                let error_msg = format!("Failed to start MCP server: {}", e);
                log::error!("{}", error_msg);
                self.set_error(error_msg.clone()).await;
                Err(error_msg)
            }
        }
    }

    pub async fn stop(&self) -> Result<(), String> {
        let mut client_lock = self.client.lock().await;
        if let Some(mut client) = client_lock.take() {
            if let Err(e) = client.disconnect().await {
                log::warn!("Error disconnecting MCP server {}: {}", self.name, e);
            }
        }
        drop(client_lock);

        self.set_tools(vec![]).await;
        self.set_state(McpServerState::Stopped).await;
        log::info!("MCP server '{}' stopped", self.name);
        Ok(())
    }

    pub async fn call_tool(&self, tool_name: String, arguments: serde_json::Value) -> Result<crate::mcp::protocol::McpToolCallResult, String> {
        let mut client_lock = self.client.lock().await;
        let client = client_lock.as_mut()
            .ok_or_else(|| "Server is not running".to_string())?;

        let timeout_secs = self.timeout_seconds().await;
        let call_result = tokio::time::timeout(
            std::time::Duration::from_secs(timeout_secs),
            client.call_tool(tool_name.clone(), arguments),
        )
        .await;

        match call_result {
            Ok(Ok(response)) => {
                Ok(crate::mcp::protocol::McpToolCallResult {
                    content: response.content,
                    is_error: response.is_error.unwrap_or(false),
                })
            }
            Ok(Err(e)) => {
                Err(format!("Tool call failed: {}", e))
            }
            Err(_) => {
                Err(format!("Tool call timed out after {} seconds", timeout_secs))
            }
        }
    }

    /// Refresh the list of tools from the server
    pub async fn refresh_tools(&self) -> Result<Vec<McpTool>, String> {
        let mut client_lock = self.client.lock().await;
        let client = client_lock.as_mut()
            .ok_or_else(|| "Server is not running".to_string())?;

        match client.list_tools().await {
            Ok(response) => {
                self.set_tools(response.tools.clone()).await;
                Ok(response.tools)
            }
            Err(e) => {
                Err(format!("Failed to list tools: {}", e))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_config_defaults() {
        let config = McpServerConfig::default();
        assert!(!config.id.is_empty());
        assert!(!config.name.is_empty());
        assert!(config.command.is_empty());
        assert!(config.enabled);
        assert_eq!(config.timeout_seconds, 30);
        assert!(matches!(config.risk_level, RiskLevel::Medium));
    }

    #[test]
    fn test_server_id_and_name_are_stable() {
        let config = McpServerConfig::default();
        let server = McpServer::new(config);
        let id = server.id().to_string();
        let name = server.name().to_string();
        assert!(!id.is_empty());
        assert_eq!(name, "New MCP Server");
    }

    #[tokio::test]
    async fn test_server_start_fails_without_command() {
        let config = McpServerConfig::default();
        let server = McpServer::new(config);
        let result = server.start().await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not configured"));
    }

    #[tokio::test]
    async fn test_server_enabled_toggle() {
        let config = McpServerConfig::default();
        let server = McpServer::new(config);
        assert!(server.is_enabled().await);
        server.set_enabled(false).await;
        assert!(!server.is_enabled().await);
        server.set_enabled(true).await;
        assert!(server.is_enabled().await);
    }

    #[test]
    fn test_risk_level_serialization() {
        assert!(serde_json::to_string(&RiskLevel::Low).unwrap().contains("low"));
        assert!(serde_json::to_string(&RiskLevel::Medium).unwrap().contains("medium"));
        assert!(serde_json::to_string(&RiskLevel::High).unwrap().contains("high"));
    }

    #[test]
    fn test_server_state_serialization() {
        assert!(serde_json::to_string(&McpServerState::Stopped).unwrap().contains("stopped"));
        assert!(serde_json::to_string(&McpServerState::Starting).unwrap().contains("starting"));
        assert!(serde_json::to_string(&McpServerState::Running).unwrap().contains("running"));
        assert!(serde_json::to_string(&McpServerState::Error).unwrap().contains("error"));
    }
}
