use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tauri::Emitter;

use crate::mcp::protocol::{McpTool, McpToolCallRequest, McpToolCallResult};
use crate::mcp::server::{McpServer, McpServerConfig, McpServerState, RiskLevel as McpRiskLevel};
use crate::tools::catalog::{ToolCatalog, ToolCatalogUpdate, RiskLevel, ToolSource};

#[derive(Clone)]
pub struct McpManager {
    servers: Arc<Mutex<HashMap<String, Arc<McpServer>>>>,
    catalog: Arc<ToolCatalog>,
    event_emitter: Arc<RwLock<Option<tauri::AppHandle>>>,
}

impl McpManager {
    pub fn new() -> Self {
        Self {
            servers: Arc::new(Mutex::new(HashMap::new())),
            catalog: Arc::new(ToolCatalog::new()),
            event_emitter: Arc::new(RwLock::new(None)),
        }
    }

    /// Set the event emitter (Tauri AppHandle)
    pub fn set_event_emitter(&self, handle: tauri::AppHandle) {
        let mut emitter = self.event_emitter.blocking_write();
        *emitter = Some(handle);
    }

    /// Get the tool catalog
    pub fn catalog(&self) -> Arc<ToolCatalog> {
        self.catalog.clone()
    }

    async fn emit_event(&self, update: ToolCatalogUpdate) {
        let emitter = self.event_emitter.read().await;
        if let Some(handle) = emitter.as_ref() {
            let _ = handle.emit("tool_catalog_update", &update);
        }
    }

    /// Add and optionally start an MCP server, registering its tools in the catalog
    pub async fn add_server(&self, config: McpServerConfig) -> Result<String> {
        let server = Arc::new(McpServer::new(config));
        let id = server.id().to_string();
        let name = server.name().to_string();
        
        {
            let mut servers = self.servers.lock().await;
            servers.insert(id.clone(), server.clone());
        }

        // Auto-start if enabled
        let should_start = server.is_enabled().await;
        if should_start {
            match server.start().await {
                Ok(()) => {
                    // Register tools in catalog
                    let tools = server.tools().await;
                    let risk = self.mcp_risk_to_catalog_risk(
                        server.config.lock().await.risk_level
                    );
                    let tool_count = tools.len();
                    
                    self.catalog.register_mcp_tools(
                        id.clone(),
                        name.clone(),
                        tools,
                        risk,
                    ).await;

                    self.emit_event(ToolCatalogUpdate::ServerRegistered {
                        server_id: id.clone(),
                        server_name: name,
                        tool_count,
                    }).await;
                }
                Err(e) => {
                    log::warn!("Failed to start MCP server '{}': {}", server.name(), e);
                }
            }
        }

        Ok(id)
    }

    /// Remove an MCP server and unregister its tools
    pub async fn remove_server(&self, server_id: &str) -> Result<()> {
        let server_name = {
            let mut servers = self.servers.lock().await;
            if let Some(server) = servers.remove(server_id) {
                if server.state().await == McpServerState::Running {
                    let _ = server.stop().await;
                }
                server.name().to_string()
            } else {
                return Ok(());
            }
        };

        // Count tools before removal
        let tools_removed = self.catalog
            .list_by_source(&ToolSource::Mcp {
                server_id: server_id.to_string(),
                server_name: server_name.clone(),
            })
            .await
            .len();

        // Unregister from catalog
        self.catalog.unregister_mcp_server(server_id).await;

        self.emit_event(ToolCatalogUpdate::ServerUnregistered {
            server_id: server_id.to_string(),
            tools_removed,
        }).await;

        Ok(())
    }

    /// Start an MCP server and register its tools
    pub async fn start_server(&self, server_id: &str) -> Result<()> {
        let server = self.get_server(server_id).await
            .ok_or_else(|| anyhow::anyhow!("Server not found: {}", server_id))?;

        if !server.is_enabled().await {
            anyhow::bail!("Server is disabled");
        }

        if server.state().await == McpServerState::Running {
            anyhow::bail!("Server is already running");
        }

        server.start().await.map_err(|e| anyhow::anyhow!("{}", e))?;

        // Register tools
        let tools = server.tools().await;
        let risk = self.mcp_risk_to_catalog_risk(
            server.config.lock().await.risk_level
        );
        let tool_count = tools.len();

        self.catalog.register_mcp_tools(
            server_id.to_string(),
            server.name().to_string(),
            tools,
            risk,
        ).await;

        self.emit_event(ToolCatalogUpdate::ServerRegistered {
            server_id: server_id.to_string(),
            server_name: server.name().to_string(),
            tool_count,
        }).await;

        Ok(())
    }

    /// Stop an MCP server and unregister its tools
    pub async fn stop_server(&self, server_id: &str) -> Result<()> {
        let server = self.get_server(server_id).await
            .ok_or_else(|| anyhow::anyhow!("Server not found: {}", server_id))?;

        if server.state().await == McpServerState::Stopped {
            return Ok(());
        }

        server.stop().await.map_err(|e| anyhow::anyhow!("{}", e))?;

        // Unregister tools
        self.catalog.unregister_mcp_server(server_id).await;

        Ok(())
    }

    pub async fn get_server(&self, server_id: &str) -> Option<Arc<McpServer>> {
        self.servers.lock().await.get(server_id).cloned()
    }

    pub async fn list_servers(&self) -> Vec<McpServerInfo> {
        let servers = self.servers.lock().await;
        let mut result = Vec::new();
        for s in servers.values() {
            result.push(McpServerInfo {
                id: s.id().to_string(),
                name: s.name().to_string(),
                enabled: s.is_enabled().await,
                state: s.state().await,
                last_error: s.last_error().await,
                tool_count: s.tools().await.len(),
            });
        }
        result
    }

    pub async fn enable_server(&self, server_id: &str) -> Result<()> {
        let servers = self.servers.lock().await;
        let server = servers.get(server_id)
            .ok_or_else(|| anyhow::anyhow!("Server not found: {}", server_id))?;
        server.set_enabled(true).await;
        Ok(())
    }

    pub async fn disable_server(&self, server_id: &str) -> Result<()> {
        let servers = self.servers.lock().await;
        let server = servers.get(server_id)
            .ok_or_else(|| anyhow::anyhow!("Server not found: {}", server_id))?;
        server.set_enabled(false).await;
        if server.state().await == McpServerState::Running {
            let _ = server.stop().await;
        }
        // Unregister tools
        drop(servers);
        self.catalog.unregister_mcp_server(server_id).await;
        Ok(())
    }

    /// List all tools from all running MCP servers
    pub async fn list_all_tools(&self) -> Vec<McpToolWithServer> {
        let servers = self.servers.lock().await;
        let mut tools = Vec::new();
        
        for server in servers.values() {
            if server.state().await == McpServerState::Running {
                let risk = {
                    let cfg = server.config.lock().await;
                    cfg.risk_level
                };
                let server_tools = server.tools().await;
                for tool in server_tools {
                    tools.push(McpToolWithServer {
                        server_id: server.id().to_string(),
                        server_name: server.name().to_string(),
                        tool,
                        risk_level: risk,
                    });
                }
            }
        }
        
        tools
    }

    /// Call a tool by name (searches both MCP and catalog)
    pub async fn call_tool(&self, request: McpToolCallRequest) -> Result<McpToolCallResult> {
        let server = self.get_server(&request.server_id).await
            .ok_or_else(|| anyhow::anyhow!("Server not found: {}", request.server_id))?;

        if server.state().await != McpServerState::Running {
            anyhow::bail!("Server is not running");
        }

        server.call_tool(request.tool_name, request.arguments).await
            .map_err(|e| anyhow::anyhow!("{}", e))
    }

    /// Call a tool by name using the unified catalog
    pub async fn call_tool_by_name(
        &self,
        tool_name: &str,
        arguments: serde_json::Value,
    ) -> Result<McpToolCallResult> {
        // Find tool in catalog
        let entry = self.catalog.get(tool_name).await
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", tool_name))?;

        // Get server ID from source
        let server_id = match &entry.source {
            ToolSource::Mcp { server_id, .. } => server_id.clone(),
            ToolSource::BuiltIn => {
                anyhow::bail!("Built-in tools should be handled by ToolRegistry");
            }
        };

        self.call_tool(McpToolCallRequest {
            server_id,
            tool_name: tool_name.to_string(),
            arguments,
        }).await
    }

    /// Refresh tools for all running servers
    pub async fn refresh_tools(&self) -> Result<()> {
        let servers = self.servers.lock().await;
        
        for server in servers.values() {
            if server.state().await == McpServerState::Running {
                // Re-fetch tools from server
                if let Ok(tools) = server.refresh_tools().await {
                    let risk = self.mcp_risk_to_catalog_risk(
                        server.config.lock().await.risk_level
                    );
                    
                    // Unregister old tools first
                    self.catalog.unregister_mcp_server(server.id()).await;
                    
                    // Register new tools
                    self.catalog.register_mcp_tools(
                        server.id().to_string(),
                        server.name().to_string(),
                        tools,
                        risk,
                    ).await;
                }
            }
        }
        
        Ok(())
    }

    /// Get catalog statistics
    pub async fn catalog_stats(&self) -> crate::tools::catalog::ToolCatalogStats {
        self.catalog.stats().await
    }

    fn mcp_risk_to_catalog_risk(&self, risk: McpRiskLevel) -> RiskLevel {
        match risk {
            McpRiskLevel::Low => RiskLevel::Low,
            McpRiskLevel::Medium => RiskLevel::Medium,
            McpRiskLevel::High => RiskLevel::High,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub state: McpServerState,
    pub last_error: Option<String>,
    #[serde(default)]
    pub tool_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolWithServer {
    pub server_id: String,
    pub server_name: String,
    pub tool: McpTool,
    pub risk_level: McpRiskLevel,
}

impl Default for McpManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_manager_starts_empty() {
        let manager = McpManager::new();
        assert!(manager.list_servers().await.is_empty());
        assert!(manager.list_all_tools().await.is_empty());
        assert!(manager.catalog().list().await.is_empty());
    }

    #[tokio::test]
    async fn test_add_server_returns_id() {
        let manager = McpManager::new();
        let id = manager.add_server(McpServerConfig::default()).await.unwrap();
        assert!(!id.is_empty());
        assert_eq!(manager.list_servers().await.len(), 1);
    }

    #[tokio::test]
    async fn test_remove_server() {
        let manager = McpManager::new();
        let id = manager.add_server(McpServerConfig::default()).await.unwrap();
        manager.remove_server(&id).await.unwrap();
        assert!(manager.list_servers().await.is_empty());
        assert!(manager.catalog().list().await.is_empty());
    }

    #[tokio::test]
    async fn test_enable_disable_server() {
        let manager = McpManager::new();
        let mut config = McpServerConfig::default();
        config.name = "Test".to_string();
        let id = manager.add_server(config).await.unwrap();

        assert!(manager.list_servers().await[0].enabled);
        manager.disable_server(&id).await.unwrap();
        assert!(!manager.list_servers().await[0].enabled);
        manager.enable_server(&id).await.unwrap();
        assert!(manager.list_servers().await[0].enabled);
    }

    #[tokio::test]
    async fn test_start_disabled_server_fails() {
        let manager = McpManager::new();
        let mut config = McpServerConfig::default();
        config.enabled = false;
        let id = manager.add_server(config).await.unwrap();
        assert!(manager.start_server(&id).await.is_err());
    }

    #[tokio::test]
    async fn test_start_server_without_command_fails() {
        let manager = McpManager::new();
        let id = manager.add_server(McpServerConfig::default()).await.unwrap();
        assert!(manager.start_server(&id).await.is_err());
    }

    #[tokio::test]
    async fn test_stop_non_running_server_succeeds() {
        let manager = McpManager::new();
        let id = manager.add_server(McpServerConfig::default()).await.unwrap();
        assert!(manager.stop_server(&id).await.is_ok());
    }

    #[tokio::test]
    async fn test_call_tool_by_name_not_found() {
        let manager = McpManager::new();
        let result = manager.call_tool_by_name("nonexistent", serde_json::json!({})).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_catalog_stats() {
        let manager = McpManager::new();
        let stats = manager.catalog_stats().await;
        assert_eq!(stats.total, 0);
    }
}
