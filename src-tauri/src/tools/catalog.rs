use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::mcp::protocol::McpTool;
use crate::providers::provider_trait::ToolDefinition;

/// Tool source identifier
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ToolSource {
    BuiltIn,
    Mcp { server_id: String, server_name: String },
}

/// Unified tool entry in the catalog
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolEntry {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    pub risk_level: RiskLevel,
    pub source: ToolSource,
    pub enabled: bool,
    pub requires_confirmation: bool,
}

/// Risk level for tool operations
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

impl Default for RiskLevel {
    fn default() -> Self {
        Self::Medium
    }
}

impl ToolEntry {
    pub fn to_tool_definition(&self) -> ToolDefinition {
        ToolDefinition {
            tool_type: "function".to_string(),
            function: crate::providers::provider_trait::FunctionDefinition {
                name: self.name.clone(),
                description: self.description.clone(),
                parameters: self.parameters.clone(),
            },
        }
    }

    /// Create from built-in tool definition
    pub fn from_builtin(
        name: String,
        description: String,
        parameters: serde_json::Value,
        risk_level: RiskLevel,
    ) -> Self {
        Self {
            name,
            description,
            parameters,
            risk_level,
            source: ToolSource::BuiltIn,
            enabled: true,
            requires_confirmation: risk_level != RiskLevel::Low,
        }
    }

    /// Create from MCP tool
    pub fn from_mcp(tool: McpTool, server_id: String, server_name: String, risk_level: RiskLevel) -> Self {
        Self {
            name: tool.name,
            description: tool.description,
            parameters: tool.inputSchema,
            risk_level,
            source: ToolSource::Mcp { server_id, server_name },
            enabled: true,
            requires_confirmation: risk_level != RiskLevel::Low,
        }
    }
}

/// Unified tool catalog that federates built-in and MCP tools
pub struct ToolCatalog {
    tools: Arc<RwLock<HashMap<String, ToolEntry>>>,
}

impl ToolCatalog {
    pub fn new() -> Self {
        Self {
            tools: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a tool in the catalog
    pub async fn register(&self, entry: ToolEntry) {
        let mut tools = self.tools.write().await;
        tools.insert(entry.name.clone(), entry);
    }

    /// Unregister a tool by name
    pub async fn unregister(&self, name: &str) {
        let mut tools = self.tools.write().await;
        tools.remove(name);
    }

    /// Unregister all tools from a specific MCP server
    pub async fn unregister_mcp_server(&self, server_id: &str) {
        let mut tools = self.tools.write().await;
        tools.retain(|_, entry| {
            !matches!(&entry.source, ToolSource::Mcp { server_id: sid, .. } if sid == server_id)
        });
    }

    /// Get a tool by name
    pub async fn get(&self, name: &str) -> Option<ToolEntry> {
        let tools = self.tools.read().await;
        tools.get(name).cloned()
    }

    /// List all tools
    pub async fn list(&self) -> Vec<ToolEntry> {
        let tools = self.tools.read().await;
        tools.values().cloned().collect()
    }

    /// List all enabled tools
    pub async fn list_enabled(&self) -> Vec<ToolEntry> {
        let tools = self.tools.read().await;
        tools.values().filter(|t| t.enabled).cloned().collect()
    }

    /// Get all tool definitions for provider
    pub async fn get_definitions(&self) -> Vec<(String, ToolDefinition)> {
        let tools = self.tools.read().await;
        tools
            .values()
            .filter(|t| t.enabled)
            .map(|entry| (entry.name.clone(), entry.to_tool_definition()))
            .collect()
    }

    /// Enable a tool
    pub async fn enable(&self, name: &str) -> Result<()> {
        let mut tools = self.tools.write().await;
        if let Some(entry) = tools.get_mut(name) {
            entry.enabled = true;
            Ok(())
        } else {
            anyhow::bail!("Tool not found: {}", name)
        }
    }

    /// Disable a tool
    pub async fn disable(&self, name: &str) -> Result<()> {
        let mut tools = self.tools.write().await;
        if let Some(entry) = tools.get_mut(name) {
            entry.enabled = false;
            Ok(())
        } else {
            anyhow::bail!("Tool not found: {}", name)
        }
    }

    /// Check if a tool requires confirmation
    pub async fn requires_confirmation(&self, name: &str) -> bool {
        let tools = self.tools.read().await;
        tools.get(name).map(|t| t.requires_confirmation).unwrap_or(true)
    }

    /// Get risk level for a tool
    pub async fn get_risk_level(&self, name: &str) -> Option<RiskLevel> {
        let tools = self.tools.read().await;
        tools.get(name).map(|t| t.risk_level)
    }

    /// Get tools by source
    pub async fn list_by_source(&self, source: &ToolSource) -> Vec<ToolEntry> {
        let tools = self.tools.read().await;
        tools
            .values()
            .filter(|t| &t.source == source)
            .cloned()
            .collect()
    }

    /// Register multiple MCP tools from a server
    pub async fn register_mcp_tools(
        &self,
        server_id: String,
        server_name: String,
        tools: Vec<McpTool>,
        risk_level: RiskLevel,
    ) {
        for tool in tools {
            let entry = ToolEntry::from_mcp(tool, server_id.clone(), server_name.clone(), risk_level);
            self.register(entry).await;
        }
    }

    /// Get catalog statistics
    pub async fn stats(&self) -> ToolCatalogStats {
        let tools = self.tools.read().await;
        let mut stats = ToolCatalogStats::default();
        
        for entry in tools.values() {
            stats.total += 1;
            if entry.enabled {
                stats.enabled += 1;
            }
            match &entry.source {
                ToolSource::BuiltIn => stats.builtin += 1,
                ToolSource::Mcp { .. } => stats.mcp += 1,
            }
            match entry.risk_level {
                RiskLevel::Low => stats.low_risk += 1,
                RiskLevel::Medium => stats.medium_risk += 1,
                RiskLevel::High => stats.high_risk += 1,
            }
        }
        
        stats
    }
}

impl Default for ToolCatalog {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolCatalogStats {
    pub total: usize,
    pub enabled: usize,
    pub builtin: usize,
    pub mcp: usize,
    pub low_risk: usize,
    pub medium_risk: usize,
    pub high_risk: usize,
}

/// Tool catalog update event
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ToolCatalogUpdate {
    Added { tool_name: String, source: ToolSource },
    Removed { tool_name: String, source: ToolSource },
    Enabled { tool_name: String },
    Disabled { tool_name: String },
    ServerRegistered { server_id: String, server_name: String, tool_count: usize },
    ServerUnregistered { server_id: String, tools_removed: usize },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_catalog_starts_empty() {
        let catalog = ToolCatalog::new();
        assert!(catalog.list().await.is_empty());
    }

    #[tokio::test]
    async fn test_register_builtin_tool() {
        let catalog = ToolCatalog::new();
        let entry = ToolEntry::from_builtin(
            "test_tool".to_string(),
            "A test tool".to_string(),
            serde_json::json!({"type": "object"}),
            RiskLevel::Low,
        );
        catalog.register(entry).await;
        
        let tools = catalog.list().await;
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "test_tool");
        assert!(matches!(tools[0].source, ToolSource::BuiltIn));
    }

    #[tokio::test]
    async fn test_register_mcp_tool() {
        let catalog = ToolCatalog::new();
        let mcp_tool = McpTool {
            name: "mcp_tool".to_string(),
            description: Some("MCP tool".to_string()),
            input_schema: serde_json::json!({"type": "object"}),
        };
        let entry = ToolEntry::from_mcp(
            mcp_tool,
            "server-1".to_string(),
            "Test Server".to_string(),
            RiskLevel::Medium,
        );
        catalog.register(entry).await;
        
        let tools = catalog.list().await;
        assert_eq!(tools.len(), 1);
        assert!(matches!(tools[0].source, ToolSource::Mcp { .. }));
    }

    #[tokio::test]
    async fn test_unregister_tool() {
        let catalog = ToolCatalog::new();
        let entry = ToolEntry::from_builtin(
            "test_tool".to_string(),
            "A test tool".to_string(),
            serde_json::json!({}),
            RiskLevel::Low,
        );
        catalog.register(entry).await;
        assert_eq!(catalog.list().await.len(), 1);
        
        catalog.unregister("test_tool").await;
        assert!(catalog.list().await.is_empty());
    }

    #[tokio::test]
    async fn test_unregister_mcp_server() {
        let catalog = ToolCatalog::new();
        
        // Register two MCP tools from same server
        catalog.register_mcp_tools(
            "server-1".to_string(),
            "Test Server".to_string(),
            vec![
                McpTool { name: "tool1".to_string(), description: None, input_schema: serde_json::json!({}) },
                McpTool { name: "tool2".to_string(), description: None, input_schema: serde_json::json!({}) },
            ],
            RiskLevel::Medium,
        ).await;
        
        // Register one from different server
        catalog.register_mcp_tools(
            "server-2".to_string(),
            "Other Server".to_string(),
            vec![McpTool { name: "tool3".to_string(), description: None, input_schema: serde_json::json!({}) }],
            RiskLevel::Low,
        ).await;
        
        assert_eq!(catalog.list().await.len(), 3);
        
        catalog.unregister_mcp_server("server-1").await;
        let tools = catalog.list().await;
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "tool3");
    }

    #[tokio::test]
    async fn test_enable_disable() {
        let catalog = ToolCatalog::new();
        let entry = ToolEntry::from_builtin(
            "test_tool".to_string(),
            "A test tool".to_string(),
            serde_json::json!({}),
            RiskLevel::Medium,
        );
        catalog.register(entry).await;
        
        catalog.disable("test_tool").await.unwrap();
        assert!(!catalog.get("test_tool").await.unwrap().enabled);
        
        catalog.enable("test_tool").await.unwrap();
        assert!(catalog.get("test_tool").await.unwrap().enabled);
    }

    #[tokio::test]
    async fn test_requires_confirmation() {
        let catalog = ToolCatalog::new();
        
        let low_risk = ToolEntry::from_builtin(
            "low_risk".to_string(),
            "Low risk".to_string(),
            serde_json::json!({}),
            RiskLevel::Low,
        );
        let high_risk = ToolEntry::from_builtin(
            "high_risk".to_string(),
            "High risk".to_string(),
            serde_json::json!({}),
            RiskLevel::High,
        );
        
        catalog.register(low_risk).await;
        catalog.register(high_risk).await;
        
        assert!(!catalog.requires_confirmation("low_risk").await);
        assert!(catalog.requires_confirmation("high_risk").await);
    }

    #[tokio::test]
    async fn test_get_definitions() {
        let catalog = ToolCatalog::new();
        let entry = ToolEntry::from_builtin(
            "test_tool".to_string(),
            "A test tool".to_string(),
            serde_json::json!({"type": "object", "properties": {"path": {"type": "string"}}}),
            RiskLevel::Low,
        );
        catalog.register(entry).await;
        
        let defs = catalog.get_definitions().await;
        assert_eq!(defs.len(), 1);
        assert_eq!(defs[0].0, "test_tool");
        assert_eq!(defs[0].1.function.name, "test_tool");
    }

    #[tokio::test]
    async fn test_stats() {
        let catalog = ToolCatalog::new();
        
        catalog.register(ToolEntry::from_builtin(
            "builtin_low".to_string(),
            "Builtin low".to_string(),
            serde_json::json!({}),
            RiskLevel::Low,
        )).await;
        
        catalog.register_mcp_tools(
            "server-1".to_string(),
            "MCP Server".to_string(),
            vec![McpTool { name: "mcp_high".to_string(), description: None, input_schema: serde_json::json!({}) }],
            RiskLevel::High,
        ).await;
        
        let stats = catalog.stats().await;
        assert_eq!(stats.total, 2);
        assert_eq!(stats.enabled, 2);
        assert_eq!(stats.builtin, 1);
        assert_eq!(stats.mcp, 1);
        assert_eq!(stats.low_risk, 1);
        assert_eq!(stats.high_risk, 1);
    }
}
