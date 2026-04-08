use serde::{Deserialize, Serialize};
use tauri::State;

use crate::config;
use crate::mcp::manager::{McpManager, McpServerInfo, McpToolWithServer};
use crate::mcp::protocol::{McpToolCallRequest, McpToolCallResult};
use crate::mcp::server::{McpServerConfig, RiskLevel};
use crate::state::AppState;
use crate::tools::catalog::{ToolEntry, ToolCatalogStats};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddServerRequest {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: std::collections::HashMap<String, String>,
    pub timeout_seconds: Option<u64>,
    pub risk_level: Option<RiskLevel>,
}

/// Add a new MCP server
#[tauri::command]
pub async fn add_mcp_server(
    request: AddServerRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut config = McpServerConfig::default();
    config.name = request.name;
    config.command = request.command;
    config.args = request.args;
    config.env = request.env;
    
    if let Some(timeout) = request.timeout_seconds {
        config.timeout_seconds = timeout;
    }
    
    if let Some(risk_level) = request.risk_level {
        config.risk_level = risk_level;
    }

    // Persist to config file before adding to runtime
    config::upsert_mcp_server(&config)
        .map_err(|e| format!("Failed to persist MCP server config: {}", e))?;

    let server_id = state.mcp_manager
        .add_server(config)
        .await
        .map_err(|e| format!("Failed to add server: {}", e))?;

    Ok(server_id)
}

/// Remove an MCP server
#[tauri::command]
pub async fn remove_mcp_server(
    server_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .remove_server(&server_id)
        .await
        .map_err(|e| format!("Failed to remove server: {}", e))?;

    // Remove from persisted config
    config::remove_mcp_server(&server_id)
        .map_err(|e| format!("Failed to remove MCP server from config: {}", e))?;

    Ok(true)
}

/// List all MCP servers
#[tauri::command]
pub async fn list_mcp_servers(
    state: State<'_, AppState>,
) -> Result<Vec<McpServerInfo>, String> {
    Ok(state.mcp_manager.list_servers().await)
}

/// Enable an MCP server
#[tauri::command]
pub async fn enable_mcp_server(
    server_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .enable_server(&server_id)
        .await
        .map_err(|e| format!("Failed to enable server: {}", e))?;

    // Persist enabled state
    if let Some(server) = state.mcp_manager.get_server(&server_id).await {
        let enabled = server.is_enabled().await;
        // Update persisted config with enabled state
        let mut servers = config::load_mcp_servers();
        if let Some(pos) = servers.iter().position(|s| s.id == server_id) {
            servers[pos].enabled = enabled;
            let _ = config::save_mcp_servers(&servers);
        }
    }

    Ok(true)
}

/// Disable an MCP server
#[tauri::command]
pub async fn disable_mcp_server(
    server_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .disable_server(&server_id)
        .await
        .map_err(|e| format!("Failed to disable server: {}", e))?;

    // Persist disabled state
    if let Some(server) = state.mcp_manager.get_server(&server_id).await {
        let enabled = server.is_enabled().await;
        let mut servers = config::load_mcp_servers();
        if let Some(pos) = servers.iter().position(|s| s.id == server_id) {
            servers[pos].enabled = enabled;
            let _ = config::save_mcp_servers(&servers);
        }
    }

    Ok(true)
}

/// Start an MCP server
#[tauri::command]
pub async fn start_mcp_server(
    server_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .start_server(&server_id)
        .await
        .map_err(|e| format!("Failed to start server: {}", e))?;
    Ok(true)
}

/// Stop an MCP server
#[tauri::command]
pub async fn stop_mcp_server(
    server_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .stop_server(&server_id)
        .await
        .map_err(|e| format!("Failed to stop server: {}", e))?;
    Ok(true)
}

/// List all available MCP tools from running servers
#[tauri::command]
pub async fn list_mcp_tools(
    state: State<'_, AppState>,
) -> Result<Vec<McpToolWithServer>, String> {
    Ok(state.mcp_manager.list_all_tools().await)
}

/// Call an MCP tool
#[tauri::command]
pub async fn call_mcp_tool(
    request: McpToolCallRequest,
    state: State<'_, AppState>,
) -> Result<McpToolCallResult, String> {
    state.mcp_manager
        .call_tool(request)
        .await
        .map_err(|e| format!("Failed to call tool: {}", e))
}

/// Call a tool by name from the unified catalog
#[tauri::command]
pub async fn call_tool_by_name(
    tool_name: String,
    arguments: serde_json::Value,
    state: State<'_, AppState>,
) -> Result<McpToolCallResult, String> {
    state.mcp_manager
        .call_tool_by_name(&tool_name, arguments)
        .await
        .map_err(|e| format!("Failed to call tool: {}", e))
}

/// List all tools from the unified catalog
#[tauri::command]
pub async fn list_catalog_tools(
    state: State<'_, AppState>,
) -> Result<Vec<ToolEntry>, String> {
    Ok(state.mcp_manager.catalog().list_enabled().await)
}

/// Get catalog statistics
#[tauri::command]
pub async fn get_catalog_stats(
    state: State<'_, AppState>,
) -> Result<ToolCatalogStats, String> {
    Ok(state.mcp_manager.catalog_stats().await)
}

/// Refresh tools for all running MCP servers
#[tauri::command]
pub async fn refresh_mcp_tools(
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .refresh_tools()
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to refresh tools: {}", e))
}

/// Enable a tool in the catalog
#[tauri::command]
pub async fn enable_tool(
    tool_name: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .catalog()
        .enable(&tool_name)
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to enable tool: {}", e))
}

/// Disable a tool in the catalog
#[tauri::command]
pub async fn disable_tool(
    tool_name: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state.mcp_manager
        .catalog()
        .disable(&tool_name)
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to disable tool: {}", e))
}
