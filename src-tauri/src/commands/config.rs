use serde::{Deserialize, Serialize};
use tauri::State;

use crate::config;
use crate::providers::anthropic::AnthropicProvider;
use crate::providers::openai::OpenAIProvider;
use crate::providers::provider_trait::ModelProvider;
use crate::state::AppState;

#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfigResponse {
    pub model_provider: String,
    pub openai_api_key_set: bool,
    pub anthropic_api_key_set: bool,
    pub workspace_path: Option<String>,
    pub theme: String,
    pub default_model: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelInfoResponse {
    pub id: String,
    pub name: String,
    pub max_tokens: u32,
}

/// Get current configuration
#[tauri::command]
pub async fn get_config(
    _state: State<'_, AppState>,
) -> Result<AppConfigResponse, String> {
    let cfg = config::load_config()
        .map_err(|e| format!("Failed to load config: {}", e))?;

    Ok(AppConfigResponse {
        model_provider: cfg.model_provider,
        openai_api_key_set: cfg.openai_key_present,
        anthropic_api_key_set: cfg.anthropic_key_present,
        workspace_path: cfg.workspace_path,
        theme: cfg.theme,
        default_model: cfg.default_model,
    })
}

/// Update configuration
#[tauri::command]
pub async fn set_config(
    key: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let cfg = config::update_config_field(&key, &value)
        .map_err(|e| format!("Failed to update config: {}", e))?;

    if key == "model_provider" || key.starts_with("openai_api_key") || key.starts_with("anthropic_api_key") {
        initialize_provider(&cfg, &state)
            .map_err(|e| format!("Failed to initialize provider: {}", e))?;
    }

    Ok(true)
}

/// Get available models for a provider
#[tauri::command]
pub async fn get_available_models(
    provider_name: String,
    _state: State<'_, AppState>,
) -> Result<Vec<ModelInfoResponse>, String> {
    let models: Vec<ModelInfoResponse> = match provider_name.as_str() {
        "openai" => OpenAIProvider::new("dummy".to_string(), None)
            .models()
            .iter()
            .map(|m| ModelInfoResponse {
                id: m.id.clone(),
                name: m.name.clone(),
                max_tokens: m.max_tokens,
            })
            .collect(),
        "anthropic" => AnthropicProvider::new("dummy".to_string(), None)
            .models()
            .iter()
            .map(|m| ModelInfoResponse {
                id: m.id.clone(),
                name: m.name.clone(),
                max_tokens: m.max_tokens,
            })
            .collect(),
        _ => Vec::new(),
    };
    Ok(models)
}

/// Validate API key for a provider
#[tauri::command]
pub async fn validate_provider_key(
    provider_name: String,
    api_key: String,
    _state: State<'_, AppState>,
) -> Result<bool, String> {
    let provider: Box<dyn ModelProvider> = match provider_name.as_str() {
        "openai" => Box::new(OpenAIProvider::new(api_key, None)),
        "anthropic" => Box::new(AnthropicProvider::new(api_key, None)),
        _ => return Err(format!("Unknown provider: {}", provider_name)),
    };

    provider
        .validate_config()
        .await
        .map_err(|e| format!("Validation failed: {}", e))
}

/// Initialize the model provider in state
fn initialize_provider(cfg: &config::AppConfig, state: &State<'_, AppState>) -> anyhow::Result<()> {
    let api_key = config::get_api_key_for_provider(cfg, &cfg.model_provider)
        .ok_or_else(|| anyhow::anyhow!("No API key configured for provider: {}", cfg.model_provider))?;

    let provider: Box<dyn ModelProvider + Send + Sync> = match cfg.model_provider.as_str() {
        "openai" => Box::new(OpenAIProvider::new(api_key, cfg.default_model.clone())),
        "anthropic" => Box::new(AnthropicProvider::new(api_key, cfg.default_model.clone())),
        _ => anyhow::bail!("Unknown provider: {}", cfg.model_provider),
    };

    let mut state_provider = state.model_provider.lock().unwrap();
    *state_provider = Some(provider);
    Ok(())
}

/// Initialize provider from config on startup
pub fn init_provider_from_config(state: &State<'_, AppState>) {
    if let Ok(cfg) = config::load_config() {
        let _ = initialize_provider(&cfg, state);
    }
}
