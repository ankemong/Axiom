//! Permission, Confirmation, Audit, and Hook Engine
//!
//! This module provides a unified policy layer for:
//! - Permission evaluation and authorization
//! - User confirmation requests for risky operations
//! - Audit logging for all tool/command executions
//! - Pre/post execution hooks for extensibility

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

use crate::tools::catalog::{RiskLevel, ToolEntry};
use crate::security::audit_log::{AuditLogger, AuditEntry};

/// Result of a permission check
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionResult {
    /// Permission granted
    Granted,
    /// Permission denied with reason
    Denied { reason: String },
    /// Confirmation required from user
    ConfirmationRequired { request: ConfirmationRequest },
}

/// Request for user confirmation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmationRequest {
    /// Unique ID for this request
    pub id: String,
    /// Type of operation being confirmed
    pub operation_type: String,
    /// Human-readable description
    pub description: String,
    /// Preview of what will happen
    pub preview: String,
    /// Risk level of the operation
    pub risk_level: RiskLevel,
    /// Optional risk note
    pub risk_note: Option<String>,
    /// Additional context
    pub context: HashMap<String, serde_json::Value>,
}

/// User's response to a confirmation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmationResponse {
    pub request_id: String,
    pub approved: bool,
    pub remember_choice: bool,
}

/// Hook execution context
#[derive(Debug, Clone)]
pub struct HookContext {
    pub operation_type: String,
    pub tool_name: Option<String>,
    pub parameters: serde_json::Value,
    pub session_id: Option<String>,
    pub workspace_path: Option<String>,
}

/// Hook result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookResult {
    pub allowed: bool,
    pub modified_parameters: Option<serde_json::Value>,
    pub message: Option<String>,
}

/// Pre-execution hook trait
#[async_trait::async_trait]
pub trait PreExecutionHook: Send + Sync {
    async fn execute(&self, context: &HookContext) -> Result<HookResult>;
}

/// Post-execution hook trait
#[async_trait::async_trait]
pub trait PostExecutionHook: Send + Sync {
    async fn execute(&self, context: &HookContext, result: &serde_json::Value) -> Result<()>;
}

/// Policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    /// Enable confirmation prompts
    pub confirmations_enabled: bool,
    /// Auto-approve low-risk operations
    pub auto_approve_low_risk: bool,
    /// Remember user choices within session
    pub remember_choices: bool,
    /// Require confirmation for network operations
    pub confirm_network_ops: bool,
    /// Require confirmation for file deletions
    pub confirm_deletions: bool,
    /// Require confirmation for command execution
    pub confirm_commands: bool,
    /// Maximum file size to auto-approve reads (bytes)
    pub max_auto_read_size: u64,
    /// Allowed command patterns (regex)
    pub allowed_commands: Vec<String>,
    /// Blocked command patterns (regex)
    pub blocked_commands: Vec<String>,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            confirmations_enabled: true,
            auto_approve_low_risk: false,
            remember_choices: true,
            confirm_network_ops: true,
            confirm_deletions: true,
            confirm_commands: true,
            max_auto_read_size: 10 * 1024 * 1024, // 10MB
            allowed_commands: Vec::new(),
            blocked_commands: Vec::new(),
        }
    }
}

/// The policy engine
pub struct PolicyEngine {
    config: RwLock<PolicyConfig>,
    audit_logger: Arc<AuditLogger>,
    pre_hooks: Mutex<Vec<Arc<dyn PreExecutionHook>>>,
    post_hooks: Mutex<Vec<Arc<dyn PostExecutionHook>>>,
    pending_confirmations: Mutex<HashMap<String, ConfirmationRequest>>,
    remembered_choices: Mutex<HashMap<String, bool>>,
}

impl PolicyEngine {
    pub fn new(audit_logger: Arc<AuditLogger>) -> Self {
        Self {
            config: RwLock::new(PolicyConfig::default()),
            audit_logger,
            pre_hooks: Mutex::new(Vec::new()),
            post_hooks: Mutex::new(Vec::new()),
            pending_confirmations: Mutex::new(HashMap::new()),
            remembered_choices: Mutex::new(HashMap::new()),
        }
    }

    /// Update policy configuration
    pub async fn update_config(&self, config: PolicyConfig) {
        let mut current = self.config.write().await;
        *current = config;
    }

    /// Get current configuration
    pub async fn get_config(&self) -> PolicyConfig {
        self.config.read().await.clone()
    }

    /// Add a pre-execution hook
    pub async fn add_pre_hook(&self, hook: Arc<dyn PreExecutionHook>) {
        let mut hooks = self.pre_hooks.lock().await;
        hooks.push(hook);
    }

    /// Add a post-execution hook
    pub async fn add_post_hook(&self, hook: Arc<dyn PostExecutionHook>) {
        let mut hooks = self.post_hooks.lock().await;
        hooks.push(hook);
    }

    /// Check permission for a tool execution
    pub async fn check_tool_permission(
        &self,
        tool: &ToolEntry,
        parameters: &serde_json::Value,
        session_id: Option<&str>,
    ) -> Result<PermissionResult> {
        let config = self.config.read().await;

        // Check if tool is enabled
        if !tool.enabled {
            return Ok(PermissionResult::Denied {
                reason: format!("Tool '{}' is disabled", tool.name),
            });
        }

        // Check remembered choices
        if config.remember_choices {
            let key = self.get_choice_key(&tool.name, parameters);
            let choices = self.remembered_choices.lock().await;
            if let Some(&approved) = choices.get(&key) {
                if approved {
                    return Ok(PermissionResult::Granted);
                } else {
                    return Ok(PermissionResult::Denied {
                        reason: "Previously denied by user".to_string(),
                    });
                }
            }
        }

        // Auto-approve low-risk if configured
        if config.auto_approve_low_risk && tool.risk_level == RiskLevel::Low {
            return Ok(PermissionResult::Granted);
        }

        // Check if confirmation is required based on risk level and tool settings
        if tool.requires_confirmation {
            if !config.confirmations_enabled {
                return Ok(PermissionResult::Granted);
            }

            // Create confirmation request
            let request = self.create_confirmation_request(
                &tool.name,
                &tool.description,
                parameters,
                &tool.risk_level,
            ).await;

            Ok(PermissionResult::ConfirmationRequired { request })
        } else {
            Ok(PermissionResult::Granted)
        }
    }

    /// Check permission for command execution
    pub async fn check_command_permission(
        &self,
        command: &str,
        cwd: &str,
    ) -> Result<PermissionResult> {
        let config = self.config.read().await;

        // Check blocked commands
        for pattern in &config.blocked_commands {
            if self.matches_pattern(command, pattern) {
                return Ok(PermissionResult::Denied {
                    reason: format!("Command matches blocked pattern: {}", pattern),
                });
            }
        }

        // Check allowed commands
        for pattern in &config.allowed_commands {
            if self.matches_pattern(command, pattern) {
                return Ok(PermissionResult::Granted);
            }
        }

        // Require confirmation for unlisted commands
        if config.confirm_commands {
            let request = ConfirmationRequest {
                id: uuid::Uuid::new_v4().to_string(),
                operation_type: "command_exec".to_string(),
                description: format!("Execute command: {}", command),
                preview: format!("$ {}", command),
                risk_level: RiskLevel::High,
                risk_note: Some("Command execution can modify your system".to_string()),
                context: [
                    ("cwd".to_string(), serde_json::json!(cwd)),
                ].into_iter().collect(),
            };

            return Ok(PermissionResult::ConfirmationRequired { request });
        }

        Ok(PermissionResult::Granted)
    }

    /// Process user's confirmation response
    pub async fn process_confirmation(&self, response: ConfirmationResponse) -> Result<bool> {
        let mut pending = self.pending_confirmations.lock().await;
        
        if let Some(request) = pending.remove(&response.request_id) {
            if response.remember_choice {
                let key = self.get_choice_key(
                    &request.operation_type,
                    &serde_json::json!(request.context),
                );
                let mut choices = self.remembered_choices.lock().await;
                choices.insert(key, response.approved);
            }
            Ok(response.approved)
        } else {
            Err(anyhow::anyhow!("Unknown confirmation request: {}", response.request_id))
        }
    }

    /// Run pre-execution hooks
    pub async fn run_pre_hooks(&self, context: &HookContext) -> Result<HookResult> {
        let hooks = self.pre_hooks.lock().await;
        let mut result = HookResult {
            allowed: true,
            modified_parameters: None,
            message: None,
        };

        for hook in hooks.iter() {
            let hook_result = hook.execute(context).await?;
            if !hook_result.allowed {
                result.allowed = false;
                result.message = hook_result.message;
                return Ok(result);
            }
            if hook_result.modified_parameters.is_some() {
                result.modified_parameters = hook_result.modified_parameters;
            }
        }

        Ok(result)
    }

    /// Run post-execution hooks
    pub async fn run_post_hooks(
        &self,
        context: &HookContext,
        execution_result: &serde_json::Value,
    ) -> Result<()> {
        let hooks = self.post_hooks.lock().await;

        for hook in hooks.iter() {
            hook.execute(context, execution_result).await?;
        }

        Ok(())
    }

    /// Log tool execution for audit
    pub async fn log_tool_execution(
        &self,
        tool_name: &str,
        parameters: &serde_json::Value,
        result: &serde_json::Value,
        success: bool,
        session_id: Option<&str>,
    ) -> Result<()> {
        let entry = AuditEntry::new(
            session_id.map(|s| s.to_string()),
            format!("tool_{}", tool_name),
            tool_name.to_string(),
            Some(parameters.clone()),
            Some("policy_engine".to_string()),
        );

        self.audit_logger.log(entry)?;

        Ok(())
    }

    /// Create a confirmation request
    async fn create_confirmation_request(
        &self,
        tool_name: &str,
        description: &str,
        parameters: &serde_json::Value,
        risk_level: &RiskLevel,
    ) -> ConfirmationRequest {
        let request = ConfirmationRequest {
            id: uuid::Uuid::new_v4().to_string(),
            operation_type: tool_name.to_string(),
            description: description.to_string(),
            preview: format!("Tool: {}\nParameters: {}", tool_name, serde_json::to_string_pretty(parameters).unwrap_or_default()),
            risk_level: risk_level.clone(),
            risk_note: self.get_risk_note(risk_level),
            context: HashMap::new(),
        };

        let mut pending = self.pending_confirmations.lock().await;
        pending.insert(request.id.clone(), request.clone());

        request
    }

    /// Get risk note for a risk level
    fn get_risk_note(&self, level: &RiskLevel) -> Option<String> {
        match level {
            RiskLevel::Low => None,
            RiskLevel::Medium => Some("This operation modifies files".to_string()),
            RiskLevel::High => Some("This is a high-risk operation that can modify your system".to_string()),
        }
    }

    /// Get a key for remembered choices
    fn get_choice_key(&self, operation: &str, params: &serde_json::Value) -> String {
        format!("{}:{}", operation, params.to_string())
    }

    /// Simple pattern matching (supports * wildcard)
    fn matches_pattern(&self, text: &str, pattern: &str) -> bool {
        if pattern.contains('*') {
            let parts: Vec<&str> = pattern.split('*').collect();
            if parts.len() == 2 {
                text.starts_with(parts[0]) && text.ends_with(parts[1])
            } else {
                text.contains(&pattern.replace('*', ""))
            }
        } else {
            text == pattern
        }
    }

    /// Clear remembered choices
    pub async fn clear_remembered_choices(&self) {
        let mut choices = self.remembered_choices.lock().await;
        choices.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::catalog::ToolSource;
    use std::collections::HashMap;

    fn create_test_engine() -> PolicyEngine {
        let logger = Arc::new(AuditLogger::new_in_memory());
        PolicyEngine::new(logger)
    }

    fn create_test_tool(risk: RiskLevel, requires_confirmation: bool) -> ToolEntry {
        ToolEntry {
            name: "test_tool".to_string(),
            description: "Test tool".to_string(),
            parameters: serde_json::json!({}),
            risk_level: risk,
            source: ToolSource::BuiltIn,
            enabled: true,
            requires_confirmation,
        }
    }

    #[tokio::test]
    async fn test_granted_permission() {
        let engine = create_test_engine();
        let tool = create_test_tool(RiskLevel::Low, false);

        let result = engine.check_tool_permission(&tool, &serde_json::json!({}), None).await.unwrap();
        assert!(matches!(result, PermissionResult::Granted));
    }

    #[tokio::test]
    async fn test_confirmation_required() {
        let engine = create_test_engine();
        let tool = create_test_tool(RiskLevel::High, true);

        let result = engine.check_tool_permission(&tool, &serde_json::json!({}), None).await.unwrap();
        assert!(matches!(result, PermissionResult::ConfirmationRequired { .. }));
    }

    #[tokio::test]
    async fn test_disabled_tool_denied() {
        let engine = create_test_engine();
        let mut tool = create_test_tool(RiskLevel::Low, false);
        tool.enabled = false;

        let result = engine.check_tool_permission(&tool, &serde_json::json!({}), None).await.unwrap();
        assert!(matches!(result, PermissionResult::Denied { .. }));
    }

    #[tokio::test]
    async fn test_command_blocked() {
        let engine = create_test_engine();
        let mut config = PolicyConfig::default();
        config.blocked_commands.push("rm -rf *".to_string());
        engine.update_config(config).await;

        let result = engine.check_command_permission("rm -rf *", "/tmp").await.unwrap();
        assert!(matches!(result, PermissionResult::Denied { .. }));
    }

    #[tokio::test]
    async fn test_process_confirmation() {
        let engine = create_test_engine();
        let tool = create_test_tool(PermissionRequirement::UserConfirmation, RiskLevel::High);

        let result = engine.check_tool_permission(&tool, &serde_json::json!({}), None).await.unwrap();
        
        if let PermissionResult::ConfirmationRequired { request } = result {
            let response = ConfirmationResponse {
                request_id: request.id,
                approved: true,
                remember_choice: false,
            };

            let approved = engine.process_confirmation(response).await.unwrap();
            assert!(approved);
        } else {
            panic!("Expected confirmation required");
        }
    }
}
