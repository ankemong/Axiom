use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::mcp::server::{McpServerConfig, RiskLevel};
use crate::security;

/// Application configuration - no raw secret keys stored here
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Selected model provider (anthropic, openai, etc.)
    pub model_provider: String,
    /// Whether OpenAI API key is present in secure storage
    pub openai_key_present: bool,
    /// Whether Anthropic API key is present in secure storage
    pub anthropic_key_present: bool,
    /// Last opened workspace path
    pub workspace_path: Option<String>,
    /// UI theme (light/dark)
    pub theme: String,
    /// Default model ID
    pub default_model: Option<String>,
    /// Persisted MCP server configurations
    #[serde(default)]
    pub mcp_servers: Vec<McpServerConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            model_provider: "anthropic".to_string(),
            openai_key_present: false,
            anthropic_key_present: false,
            workspace_path: None,
            theme: "dark".to_string(),
            default_model: Some("claude-3-5-sonnet-20241022".to_string()),
            mcp_servers: vec![],
        }
    }
}

/// Get the config file path
fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .context("Failed to get config directory")?
        .join("axiom");
    fs::create_dir_all(&dir)?;
    Ok(dir.join("config.json"))
}

/// Legacy config format (for migration)
#[derive(Debug, Deserialize)]
struct LegacyAppConfig {
    pub model_provider: String,
    pub openai_api_key: Option<String>,
    pub anthropic_api_key: Option<String>,
    pub workspace_path: Option<String>,
    pub theme: String,
    pub default_model: Option<String>,
}

/// Migrate from legacy config (with raw keys) to new config + secure storage
fn migrate_from_legacy_config(legacy: LegacyAppConfig) -> Result<AppConfig> {
    let mut config = AppConfig {
        model_provider: legacy.model_provider,
        openai_key_present: false,
        anthropic_key_present: false,
        workspace_path: legacy.workspace_path,
        theme: legacy.theme,
        default_model: legacy.default_model,
        mcp_servers: vec![],
    };

    if let Some(key) = legacy.openai_api_key {
        if let Err(e) = security::openai::save(&key) {
            log::warn!("Failed to migrate OpenAI key to secure storage: {}", e);
        } else {
            config.openai_key_present = true;
        }
    }

    if let Some(key) = legacy.anthropic_api_key {
        if let Err(e) = security::anthropic::save(&key) {
            log::warn!("Failed to migrate Anthropic key to secure storage: {}", e);
        } else {
            config.anthropic_key_present = true;
        }
    }

    Ok(config)
}

/// Load configuration from disk
pub fn load_config() -> Result<AppConfig> {
    let path = config_path()?;
    if path.exists() {
        let content = fs::read_to_string(&path).context("Failed to read config file")?;

        if let Ok(legacy) = serde_json::from_str::<LegacyAppConfig>(&content) {
            log::info!("Migrating from legacy config format...");
            let config = migrate_from_legacy_config(legacy)?;
            save_config(&config)?;
            return Ok(config);
        }

        let mut config =
            serde_json::from_str::<AppConfig>(&content).context("Failed to parse config file")?;

        config.openai_key_present = security::openai::exists();
        config.anthropic_key_present = security::anthropic::exists();

        Ok(config)
    } else {
        let config = AppConfig::default();
        save_config(&config)?;
        Ok(config)
    }
}

/// Save configuration to disk
pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path()?;
    let content = serde_json::to_string_pretty(config).context("Failed to serialize config")?;
    fs::write(&path, content).context("Failed to write config file")
}

/// Update a single config field
pub fn update_config_field(key: &str, value: &str) -> Result<AppConfig> {
    let mut config = load_config()?;
    match key {
        "model_provider" => config.model_provider = value.to_string(),
        "theme" => config.theme = value.to_string(),
        "default_model" => config.default_model = Some(value.to_string()),
        "workspace_path" => config.workspace_path = Some(value.to_string()),
        "openai_api_key" => {
            if value.is_empty() {
                security::openai::delete()?;
                config.openai_key_present = false;
            } else {
                security::openai::save(value)?;
                config.openai_key_present = true;
            }
        }
        "anthropic_api_key" => {
            if value.is_empty() {
                security::anthropic::delete()?;
                config.anthropic_key_present = false;
            } else {
                security::anthropic::save(value)?;
                config.anthropic_key_present = true;
            }
        }
        _ => anyhow::bail!("Unknown config key: {}", key),
    }
    save_config(&config)?;
    Ok(config)
}

/// Get API key for a provider from secure storage
pub fn get_api_key_for_provider(_config: &AppConfig, provider: &str) -> Option<String> {
    match provider {
        "openai" => security::openai::load().ok().flatten(),
        "anthropic" => security::anthropic::load().ok().flatten(),
        _ => None,
    }
}

/// Load persisted MCP server configurations from config
pub fn load_mcp_servers() -> Vec<McpServerConfig> {
    match load_config() {
        Ok(cfg) => cfg.mcp_servers,
        Err(e) => {
            log::warn!("Failed to load config for MCP servers: {}", e);
            vec![]
        }
    }
}

/// Persist MCP server configurations to config file
pub fn save_mcp_servers(servers: &[McpServerConfig]) -> Result<()> {
    let mut config = load_config()?;
    config.mcp_servers = servers.to_vec();
    save_config(&config)
}

/// Add or update a single MCP server config
pub fn upsert_mcp_server(server: &McpServerConfig) -> Result<()> {
    let mut config = load_config()?;
    // Replace existing or append
    if let Some(pos) = config.mcp_servers.iter().position(|s| s.id == server.id) {
        config.mcp_servers[pos] = server.clone();
    } else {
        config.mcp_servers.push(server.clone());
    }
    save_config(&config)
}

/// Remove an MCP server config by ID
pub fn remove_mcp_server(server_id: &str) -> Result<()> {
    let mut config = load_config()?;
    config.mcp_servers.retain(|s| s.id != server_id);
    save_config(&config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.model_provider, "anthropic");
        assert_eq!(config.theme, "dark");
        assert!(!config.openai_key_present);
        assert!(!config.anthropic_key_present);
    }
}
