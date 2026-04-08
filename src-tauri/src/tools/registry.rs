use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use crate::providers::provider_trait::ToolDefinition;
use crate::security::audit_log::AuditLogger;
use crate::tools::command_exec::CommandExec;
use crate::tools::file_reader::FileReader;
use crate::tools::file_writer::FileWriter;

/// Risk level for tool operations
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

/// Result of a tool execution
#[derive(Debug, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<ConfirmationRequest>,
}

/// A request for user confirmation before executing a risky operation
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfirmationRequest {
    pub r#type: String,
    pub preview: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_note: Option<String>,
}

/// Tool definition with metadata
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    pub risk_level: RiskLevel,
    pub executor:
        Option<Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>>,
}

impl Tool {
    pub fn new(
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
            executor: None,
        }
    }

    pub fn with_executor(
        mut self,
        executor: Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>,
    ) -> Self {
        self.executor = Some(executor);
        self
    }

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
}

/// Registry that manages all available tools
pub struct ToolRegistry {
    tools: HashMap<String, Tool>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            tools: HashMap::new(),
        };

        // Register default built-in tools
        registry.register_default_tools();
        registry
    }

    fn register_default_tools(&mut self) {
        // File Reader
        self.register(Tool::new(
            "file_reader".to_string(),
            "Read the contents of a file from the filesystem".to_string(),
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The path to the file to read"
                    }
                },
                "required": ["path"]
            }),
            RiskLevel::Low,
        ));

        // File Writer
        self.register(Tool::new(
            "file_writer".to_string(),
            "Write content to a file, creating parent directories if needed".to_string(),
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The path to the file to write"
                    },
                    "content": {
                        "type": "string",
                        "description": "The content to write to the file"
                    }
                },
                "required": ["path", "content"]
            }),
            RiskLevel::Medium,
        ));

        // Command Exec
        self.register(Tool::new(
            "command_exec".to_string(),
            "Execute a shell command in the specified working directory".to_string(),
            serde_json::json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "The shell command to execute"
                    },
                    "cwd": {
                        "type": "string",
                        "description": "The working directory for the command"
                    }
                },
                "required": ["command", "cwd"]
            }),
            RiskLevel::High,
        ));
    }

    pub fn register(&mut self, tool: Tool) {
        self.tools.insert(tool.name.clone(), tool);
    }

    pub fn get(&self, name: &str) -> Option<&Tool> {
        self.tools.get(name)
    }

    pub fn list(&self) -> Vec<&Tool> {
        self.tools.values().collect()
    }

    /// Get all tool definitions for provider
    pub fn get_definitions(&self) -> Vec<(String, ToolDefinition)> {
        self.tools
            .iter()
            .map(|(name, tool)| (name.clone(), tool.to_tool_definition()))
            .collect()
    }

    /// Get all tool executors with audit logging
    pub fn get_executors(
        &self,
        audit_logger: Arc<AuditLogger>,
    ) -> Vec<(
        String,
        Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>,
    )> {
        let mut executors: Vec<(
            String,
            Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>,
        )> = Vec::new();

        // File Reader executor
        let reader = FileReader::new();
        let audit_reader = audit_logger.clone();
        executors.push((
            "file_reader".to_string(),
            Arc::new(
                move |_name: &str, input: &serde_json::Value| -> Result<serde_json::Value> {
                    let path_str = input
                        .get("path")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| anyhow::anyhow!("Missing 'path' parameter"))?;
                    let path = std::path::Path::new(path_str);
                    let content = reader.read(path).map_err(|e| anyhow::anyhow!("{}", e))?;

                    let _ = audit_reader.log(crate::security::audit_log::AuditEntry::new(
                        None,
                        "file_read".to_string(),
                        path_str.to_string(),
                        None,
                        Some("agent_tool".to_string()),
                    ));

                    Ok(serde_json::json!({ "success": true, "content": content, "path": path_str }))
                },
            )
                as Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>,
        ));

        // File Writer executor
        let writer = FileWriter::new();
        let audit_writer = audit_logger.clone();
        executors.push((
            "file_writer".to_string(),
            Arc::new(move |_name: &str, input: &serde_json::Value| -> Result<serde_json::Value> {
                let path_str = input.get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing 'path' parameter"))?;
                let content = input.get("content")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Missing 'content' parameter"))?;
                let path = std::path::Path::new(path_str);
                writer.write(path, content)
                    .map_err(|e| anyhow::anyhow!("{}", e))?;

                let _ = audit_writer.log(crate::security::audit_log::AuditEntry::new(
                    None,
                    "file_write".to_string(),
                    path_str.to_string(),
                    Some(serde_json::json!({ "bytes": content.len() })),
                    Some("agent_tool".to_string()),
                ));

                Ok(serde_json::json!({ "success": true, "path": path_str, "bytes": content.len() }))
            }) as Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>,
        ));

        // Command Exec executor
        let executor = CommandExec::new();
        let audit_exec = audit_logger.clone();
        executors.push((
            "command_exec".to_string(),
            Arc::new(
                move |_name: &str, input: &serde_json::Value| -> Result<serde_json::Value> {
                    let cmd = input
                        .get("command")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| anyhow::anyhow!("Missing 'command' parameter"))?;
                    let cwd_str = input.get("cwd").and_then(|v| v.as_str()).unwrap_or(".");
                    let cwd = std::path::Path::new(cwd_str);
                    let output = executor
                        .execute(cmd, cwd)
                        .map_err(|e| anyhow::anyhow!("{}", e))?;

                    let _ = audit_exec.log(crate::security::audit_log::AuditEntry::new(
                        None,
                        "command_exec".to_string(),
                        cmd.to_string(),
                        Some(serde_json::json!({ "cwd": cwd_str })),
                        Some("agent_tool".to_string()),
                    ));

                    Ok(serde_json::json!({ "success": true, "output": output, "command": cmd }))
                },
            )
                as Arc<dyn Fn(&str, &serde_json::Value) -> Result<serde_json::Value> + Send + Sync>,
        ));

        executors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = ToolRegistry::new();
        assert!(registry.list().is_empty());
    }
}
