//! Provider Adapter Layer and Model Routing
//!
//! This module provides a unified interface for multiple LLM providers with:
//! - Provider adapters that normalize streaming APIs
//! - Model routing with selection, health, and fallback
//! - Provider-specific capability flags
//! - Health monitoring and automatic failover

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, RwLock};
use serde::{Deserialize, Serialize};

use super::provider_trait::{ChatRequest, ChatStreamEvent, ModelInfo, ModelProvider};

/// Provider capability flags
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProviderCapabilities {
    /// Supports streaming responses
    pub streaming: bool,
    /// Supports tool/function calling
    pub tool_calling: bool,
    /// Supports vision/image input
    pub vision: bool,
    /// Supports system prompts
    pub system_prompt: bool,
    /// Supports parallel tool calls
    pub parallel_tool_calls: bool,
    /// Maximum context length
    pub max_context_tokens: u32,
    /// Supports temperature control
    pub temperature_control: bool,
    /// Supports top_p sampling
    pub top_p_control: bool,
    /// Supports stop sequences
    pub stop_sequences: bool,
}

impl Default for ProviderCapabilities {
    fn default() -> Self {
        Self {
            streaming: true,
            tool_calling: true,
            vision: false,
            system_prompt: true,
            parallel_tool_calls: true,
            max_context_tokens: 4096,
            temperature_control: true,
            top_p_control: true,
            stop_sequences: true,
        }
    }
}

/// Anthropic capabilities
impl ProviderCapabilities {
    pub fn anthropic() -> Self {
        Self {
            streaming: true,
            tool_calling: true,
            vision: true,
            system_prompt: true,
            parallel_tool_calls: true,
            max_context_tokens: 200000,
            temperature_control: true,
            top_p_control: false, // Anthropic doesn't support top_p
            stop_sequences: false, // Anthropic uses different stop mechanism
        }
    }

    pub fn openai() -> Self {
        Self {
            streaming: true,
            tool_calling: true,
            vision: true,
            system_prompt: true,
            parallel_tool_calls: true,
            max_context_tokens: 128000,
            temperature_control: true,
            top_p_control: true,
            stop_sequences: true,
        }
    }
}

/// Health status of a provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderHealth {
    pub provider_name: String,
    pub is_healthy: bool,
    pub last_check: Option<String>,
    pub last_success: Option<String>,
    pub consecutive_failures: u32,
    pub error_message: Option<String>,
    pub response_time_ms: Option<u64>,
}

impl ProviderHealth {
    pub fn new(provider_name: &str) -> Self {
        Self {
            provider_name: provider_name.to_string(),
            is_healthy: true,
            last_check: None,
            last_success: None,
            consecutive_failures: 0,
            error_message: None,
            response_time_ms: None,
        }
    }
}

/// Provider entry in the registry
pub struct ProviderEntry {
    pub provider: Box<dyn ModelProvider>,
    pub capabilities: ProviderCapabilities,
    pub health: Arc<Mutex<ProviderHealth>>,
    pub priority: u32,
    pub enabled: bool,
}

/// Model router configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouterConfig {
    /// Enable automatic failover
    pub failover_enabled: bool,
    /// Maximum consecutive failures before marking unhealthy
    pub max_failures: u32,
    /// Health check interval in seconds
    pub health_check_interval_secs: u64,
    /// Enable health checks
    pub health_checks_enabled: bool,
    /// Preferred provider (if set, tried first)
    pub preferred_provider: Option<String>,
    /// Model aliases (alias -> model_id)
    pub model_aliases: HashMap<String, String>,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            failover_enabled: true,
            max_failures: 3,
            health_check_interval_secs: 60,
            health_checks_enabled: true,
            preferred_provider: None,
            model_aliases: HashMap::new(),
        }
    }
}

/// Model router for provider selection and failover
pub struct ModelRouter {
    providers: RwLock<HashMap<String, ProviderEntry>>,
    config: RouterConfig,
    model_to_provider: RwLock<HashMap<String, String>>,
}

impl ModelRouter {
    pub fn new(config: RouterConfig) -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
            config,
            model_to_provider: RwLock::new(HashMap::new()),
        }
    }

    /// Register a provider
    pub async fn register_provider(
        &self,
        name: String,
        provider: Box<dyn ModelProvider>,
        capabilities: ProviderCapabilities,
        priority: u32,
    ) {
        let health = Arc::new(Mutex::new(ProviderHealth::new(&name)));
        
        // Build model -> provider mapping
        let models = provider.models();
        let mut model_to_provider = self.model_to_provider.write().await;
        for model in models {
            model_to_provider.insert(model.id.clone(), name.clone());
        }
        
        let entry = ProviderEntry {
            provider,
            capabilities,
            health,
            priority,
            enabled: true,
        };
        
        let mut providers = self.providers.write().await;
        providers.insert(name, entry);
    }

    /// Get provider for a model
    pub async fn get_provider_for_model(&self, model_id: &str) -> Option<Arc<Box<dyn ModelProvider>>> {
        // Resolve alias if needed
        let model_id = self.config.model_aliases.get(model_id)
            .map(|s| s.as_str())
            .unwrap_or(model_id);
        
        let model_to_provider = self.model_to_provider.read().await;
        let provider_name = model_to_provider.get(model_id)?;
        
        let providers = self.providers.read().await;
        let entry = providers.get(provider_name)?;
        
        if !entry.enabled {
            return None;
        }
        
        // Check health
        let health = entry.health.lock().await;
        if !health.is_healthy && self.config.failover_enabled {
            // Try to find a healthy alternative
            drop(health);
            return self.find_healthy_alternative(model_id).await;
        }
        
        Some(Arc::new(entry.provider.clone_box()))
    }

    /// Get provider by name
    pub async fn get_provider(&self, name: &str) -> Option<Arc<Box<dyn ModelProvider>>> {
        let providers = self.providers.read().await;
        let entry = providers.get(name)?;
        
        if !entry.enabled {
            return None;
        }
        
        Some(Arc::new(entry.provider.clone_box()))
    }

    /// Find a healthy alternative provider
    async fn find_healthy_alternative(&self, model_id: &str) -> Option<Arc<Box<dyn ModelProvider>>> {
        let providers = self.providers.read().await;
        
        // Sort by priority
        let mut entries: Vec<_> = providers.values()
            .filter(|e| e.enabled)
            .collect();
        entries.sort_by_key(|e| e.priority);
        
        for entry in entries {
            let health = entry.health.lock().await;
            if health.is_healthy {
                // Check if this provider has the model
                let models = entry.provider.models();
                if models.iter().any(|m| m.id == model_id) {
                    return Some(Arc::new(entry.provider.clone_box()));
                }
            }
        }
        
        None
    }

    /// Get best available provider (by priority and health)
    pub async fn get_best_provider(&self) -> Option<(String, Arc<Box<dyn ModelProvider>>)> {
        let providers = self.providers.read().await;
        
        let mut entries: Vec<_> = providers.iter()
            .filter(|(_, e)| e.enabled)
            .collect();
        entries.sort_by_key(|(_, e)| e.priority);
        
        // Check preferred provider first
        if let Some(preferred) = &self.config.preferred_provider {
            if let Some(entry) = providers.get(preferred) {
                if entry.enabled {
                    let health = entry.health.lock().await;
                    if health.is_healthy {
                        return Some((preferred.clone(), Arc::new(entry.provider.clone_box())));
                    }
                }
            }
        }
        
        // Find first healthy provider
        for (name, entry) in &entries {
            let health = entry.health.lock().await;
            if health.is_healthy {
                return Some(((*name).clone(), Arc::new(entry.provider.clone_box())));
            }
        }
        
        // Fall back to first enabled provider even if unhealthy
        if let Some((name, entry)) = entries.first() {
            return Some(((*name).clone(), Arc::new(entry.provider.clone_box())));
        }
        
        None
    }

    /// Record a successful request
    pub async fn record_success(&self, provider_name: &str, response_time_ms: u64) {
        let providers = self.providers.read().await;
        if let Some(entry) = providers.get(provider_name) {
            let mut health = entry.health.lock().await;
            health.is_healthy = true;
            health.last_success = Some(chrono::Utc::now().to_rfc3339());
            health.last_check = Some(chrono::Utc::now().to_rfc3339());
            health.consecutive_failures = 0;
            health.error_message = None;
            health.response_time_ms = Some(response_time_ms);
        }
    }

    /// Record a failed request
    pub async fn record_failure(&self, provider_name: &str, error: &str) {
        let providers = self.providers.read().await;
        if let Some(entry) = providers.get(provider_name) {
            let mut health = entry.health.lock().await;
            health.consecutive_failures += 1;
            health.last_check = Some(chrono::Utc::now().to_rfc3339());
            health.error_message = Some(error.to_string());
            
            if health.consecutive_failures >= self.config.max_failures {
                health.is_healthy = false;
            }
        }
    }

    /// Get all provider health statuses
    pub async fn get_health_status(&self) -> Vec<ProviderHealth> {
        let providers = self.providers.read().await;
        let mut statuses = Vec::new();
        
        for entry in providers.values() {
            let health = entry.health.lock().await;
            statuses.push(health.clone());
        }
        
        statuses
    }

    /// Get capabilities for a provider
    pub async fn get_capabilities(&self, provider_name: &str) -> Option<ProviderCapabilities> {
        let providers = self.providers.read().await;
        providers.get(provider_name).map(|e| e.capabilities.clone())
    }

    /// List all available models across providers
    pub async fn list_all_models(&self) -> Vec<(String, ModelInfo)> {
        let providers = self.providers.read().await;
        let mut models = Vec::new();
        
        for (provider_name, entry) in providers.iter() {
            if entry.enabled {
                for model in entry.provider.models() {
                    models.push((provider_name.clone(), model.clone()));
                }
            }
        }
        
        models
    }

    /// Enable/disable a provider
    pub async fn set_provider_enabled(&self, provider_name: &str, enabled: bool) {
        let mut providers = self.providers.write().await;
        if let Some(entry) = providers.get_mut(provider_name) {
            entry.enabled = enabled;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::pin::Pin;
    use futures::Stream;

    struct MockProvider {
        name: String,
        models: Vec<ModelInfo>,
    }

    #[async_trait::async_trait]
    impl ModelProvider for MockProvider {
        fn name(&self) -> &str {
            &self.name
        }

        fn models(&self) -> &[ModelInfo] {
            &self.models
        }

        fn clone_box(&self) -> Box<dyn ModelProvider> {
            Box::new(Self {
                name: self.name.clone(),
                models: self.models.clone(),
            })
        }

        async fn chat(
            &self,
            _request: ChatRequest,
        ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<ChatStreamEvent>> + Send>>> {
            unimplemented!()
        }

        async fn validate_config(&self) -> anyhow::Result<bool> {
            Ok(true)
        }
    }

    #[tokio::test]
    async fn test_register_provider() {
        let router = ModelRouter::new(RouterConfig::default());
        
        router.register_provider(
            "test".to_string(),
            Box::new(MockProvider {
                name: "test".to_string(),
                models: vec![ModelInfo {
                    id: "model-1".to_string(),
                    name: "Model 1".to_string(),
                    max_tokens: 4096,
                }],
            }),
            ProviderCapabilities::default(),
            1,
        ).await;

        let provider = router.get_provider("test").await;
        assert!(provider.is_some());
    }

    #[tokio::test]
    async fn test_get_provider_for_model() {
        let router = ModelRouter::new(RouterConfig::default());
        
        router.register_provider(
            "test".to_string(),
            Box::new(MockProvider {
                name: "test".to_string(),
                models: vec![ModelInfo {
                    id: "model-1".to_string(),
                    name: "Model 1".to_string(),
                    max_tokens: 4096,
                }],
            }),
            ProviderCapabilities::default(),
            1,
        ).await;

        let provider = router.get_provider_for_model("model-1").await;
        assert!(provider.is_some());
        
        let provider = router.get_provider_for_model("unknown").await;
        assert!(provider.is_none());
    }

    #[tokio::test]
    async fn test_health_recording() {
        let router = ModelRouter::new(RouterConfig::default());
        
        router.register_provider(
            "test".to_string(),
            Box::new(MockProvider {
                name: "test".to_string(),
                models: vec![],
            }),
            ProviderCapabilities::default(),
            1,
        ).await;

        router.record_success("test", 100).await;
        let health = router.get_health_status().await;
        assert!(health[0].is_healthy);
        assert_eq!(health[0].response_time_ms, Some(100));

        router.record_failure("test", "Error").await;
        router.record_failure("test", "Error").await;
        router.record_failure("test", "Error").await;
        
        let health = router.get_health_status().await;
        assert!(!health[0].is_healthy);
    }

    #[tokio::test]
    async fn test_list_all_models() {
        let router = ModelRouter::new(RouterConfig::default());
        
        router.register_provider(
            "provider1".to_string(),
            Box::new(MockProvider {
                name: "provider1".to_string(),
                models: vec![
                    ModelInfo { id: "model-1".to_string(), name: "Model 1".to_string(), max_tokens: 4096 },
                ],
            }),
            ProviderCapabilities::default(),
            1,
        ).await;

        router.register_provider(
            "provider2".to_string(),
            Box::new(MockProvider {
                name: "provider2".to_string(),
                models: vec![
                    ModelInfo { id: "model-2".to_string(), name: "Model 2".to_string(), max_tokens: 8192 },
                ],
            }),
            ProviderCapabilities::default(),
            2,
        ).await;

        let models = router.list_all_models().await;
        assert_eq!(models.len(), 2);
    }
}
