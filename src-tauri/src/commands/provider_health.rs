use serde::{Deserialize, Serialize};
use tauri::State;
use std::sync::Mutex;
use chrono::{DateTime, Utc};

use crate::state::AppState;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ProviderStatus {
    Healthy,
    Degraded,
    Error,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ErrorType {
    Auth,
    RateLimit,
    Network,
    ModelUnavailable,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderError {
    pub error_type: ErrorType,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderHealth {
    pub provider_name: String,
    pub status: ProviderStatus,
    pub last_connected: Option<DateTime<Utc>>,
    pub last_error: Option<ProviderError>,
    pub available_models: Vec<String>,
    pub selected_model: Option<String>,
    pub recent_errors: Vec<ProviderError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckRequest {
    pub provider_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResponse {
    pub success: bool,
    pub status: ProviderStatus,
    pub message: Option<String>,
}

/// 简单的内存存储来记录 provider 健康状态
pub struct ProviderHealthStore {
    health: Mutex<Option<ProviderHealth>>,
    errors: Mutex<Vec<ProviderError>>,
}

impl ProviderHealthStore {
    pub fn new() -> Self {
        Self {
            health: Mutex::new(None),
            errors: Mutex::new(Vec::new()),
        }
    }

    pub fn update_health(&self, health: ProviderHealth) {
        let mut h = self.health.lock().unwrap();
        *h = Some(health);
    }

    pub fn get_health(&self) -> Option<ProviderHealth> {
        self.health.lock().unwrap().clone()
    }

    pub fn add_error(&self, error: ProviderError) {
        let mut errors = self.errors.lock().unwrap();
        errors.push(error);
        // 只保留最近 10 个错误
        if errors.len() > 10 {
            errors.remove(0);
        }
    }

    pub fn get_recent_errors(&self) -> Vec<ProviderError> {
        self.errors.lock().unwrap().clone()
    }
}

/// 获取当前 provider 健康状态
/// 实际调用 provider 的 validate_config 来确定真实状态
#[tauri::command]
pub async fn get_provider_health(
    state: State<'_, AppState>,
) -> Result<Option<ProviderHealth>, String> {
    // Get provider info without holding lock across await
    let provider_info = {
        let provider = state.model_provider.lock().unwrap();
        provider.as_ref().map(|p| {
            (
                p.name().to_string(),
                p.models().iter().map(|m| m.id.clone()).collect::<Vec<_>>(),
            )
        })
    };

    match provider_info {
        Some((name, models)) => {
            // Actually validate the provider config
            let validation_result = {
                let provider = state.model_provider.lock().unwrap();
                provider.as_ref().map(|p| {
                    // Use tokio::task::spawn_blocking to avoid holding the async lock
                    let provider_clone = p.clone_box();
                    tokio::spawn(async move {
                        provider_clone.validate_config().await
                    })
                })
            };

            let (status, last_error) = match validation_result {
                Some(handle) => {
                    match handle.await.map_err(|e| e.to_string())? {
                        Ok(true) => (ProviderStatus::Healthy, None),
                        Ok(false) => (ProviderStatus::Error, Some("Provider validation failed".to_string())),
                        Err(e) => {
                            let error_type = classify_error(&e.to_string());
                            (
                                ProviderStatus::Error,
                                Some(format!("Validation error: {}", e)),
                            )
                        }
                    }
                }
                None => (ProviderStatus::Unknown, None),
            };

            let health = ProviderHealth {
                provider_name: name,
                status,
                last_connected: if status == ProviderStatus::Healthy {
                    Some(Utc::now())
                } else {
                    None
                },
                last_error: last_error.map(|msg| ProviderError {
                    error_type: ErrorType::Unknown,
                    message: msg,
                    timestamp: Utc::now(),
                }),
                available_models: models,
                selected_model: None,
                recent_errors: Vec::new(),
            };

            Ok(Some(health))
        }
        None => Ok(None),
    }
}

/// 运行健康检查 - 实际调用 provider 的 validate_config
#[tauri::command]
pub async fn check_provider_health(
    request: HealthCheckRequest,
    state: State<'_, AppState>,
) -> Result<HealthCheckResponse, String> {
    // Check if there's a provider and it matches, without holding lock across await
    let provider_info = {
        let provider = state.model_provider.lock().unwrap();
        provider.as_ref().map(|p| {
            (
                p.name().to_string(),
                p.models().iter().map(|m| m.id.clone()).collect::<Vec<_>>(),
            )
        })
    };

    match provider_info {
        Some((name, _models)) if name == request.provider_name => {
            // Actually validate by calling the provider's validate_config
            let validation_result = {
                let provider = state.model_provider.lock().unwrap();
                provider.as_ref().map(|p| {
                    let provider_clone = p.clone_box();
                    tokio::spawn(async move {
                        provider_clone.validate_config().await
                    })
                })
            };

            match validation_result {
                Some(handle) => {
                    match handle.await.map_err(|e| e.to_string())? {
                        Ok(true) => Ok(HealthCheckResponse {
                            success: true,
                            status: ProviderStatus::Healthy,
                            message: Some(format!("{} is healthy and responding correctly", name)),
                        }),
                        Ok(false) => Ok(HealthCheckResponse {
                            success: false,
                            status: ProviderStatus::Error,
                            message: Some(format!("{} validation failed - check your API key", name)),
                        }),
                        Err(e) => {
                            let error_type = classify_error(&e.to_string());
                            Ok(HealthCheckResponse {
                                success: false,
                                status: match error_type {
                                    ErrorType::Auth => ProviderStatus::Error,
                                    ErrorType::RateLimit => ProviderStatus::Degraded,
                                    ErrorType::Network => ProviderStatus::Degraded,
                                    ErrorType::ModelUnavailable => ProviderStatus::Degraded,
                                    ErrorType::Unknown => ProviderStatus::Error,
                                },
                                message: Some(format!("{} error: {}", name, e)),
                            })
                        }
                    }
                }
                None => Ok(HealthCheckResponse {
                    success: false,
                    status: ProviderStatus::Unknown,
                    message: Some("Provider not active".to_string()),
                }),
            }
        }
        Some((name, _)) => Ok(HealthCheckResponse {
            success: false,
            status: ProviderStatus::Unknown,
            message: Some(format!("Active provider is '{}', not '{}'", name, request.provider_name)),
        }),
        None => Ok(HealthCheckResponse {
            success: false,
            status: ProviderStatus::Unknown,
            message: Some("No provider configured. Please set your API key in settings.".to_string()),
        }),
    }
}

/// Classify an error string into an ErrorType
fn classify_error(error_msg: &str) -> ErrorType {
    let lower = error_msg.to_lowercase();
    if lower.contains("401") || lower.contains("403") || lower.contains("unauthorized") || lower.contains("authentication") {
        ErrorType::Auth
    } else if lower.contains("429") || lower.contains("rate limit") || lower.contains("too many") {
        ErrorType::RateLimit
    } else if lower.contains("network") || lower.contains("connection") || lower.contains("timeout") || lower.contains("dns") {
        ErrorType::Network
    } else if lower.contains("model") || lower.contains("not found") {
        ErrorType::ModelUnavailable
    } else {
        ErrorType::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_auth_errors() {
        assert!(matches!(classify_error("401 Unauthorized"), ErrorType::Auth));
        assert!(matches!(classify_error("403 Forbidden"), ErrorType::Auth));
        assert!(matches!(classify_error("Authentication failed"), ErrorType::Auth));
    }

    #[test]
    fn test_classify_rate_limit_errors() {
        assert!(matches!(classify_error("429 Too Many Requests"), ErrorType::RateLimit));
        assert!(matches!(classify_error("Rate limit exceeded"), ErrorType::RateLimit));
    }

    #[test]
    fn test_classify_network_errors() {
        assert!(matches!(classify_error("Network error"), ErrorType::Network));
        assert!(matches!(classify_error("Connection refused"), ErrorType::Network));
        assert!(matches!(classify_error("Request timeout"), ErrorType::Network));
        assert!(matches!(classify_error("DNS lookup failed"), ErrorType::Network));
    }

    #[test]
    fn test_classify_model_unavailable_errors() {
        assert!(matches!(classify_error("Model not found"), ErrorType::ModelUnavailable));
    }

    #[test]
    fn test_classify_unknown_errors() {
        assert!(matches!(classify_error("Some random error"), ErrorType::Unknown));
        assert!(matches!(classify_error("Internal server error 500"), ErrorType::Unknown));
    }

    #[test]
    fn test_provider_health_store_add_error_keeps_last_10() {
        let store = ProviderHealthStore::new();
        for i in 0..15 {
            store.add_error(ProviderError {
                error_type: ErrorType::Unknown,
                message: format!("Error {}", i),
                timestamp: Utc::now(),
            });
        }
        let errors = store.get_recent_errors();
        assert_eq!(errors.len(), 10);
        // Should keep the most recent 10 (errors 5-14)
        assert_eq!(errors[0].message, "Error 5");
        assert_eq!(errors[9].message, "Error 14");
    }

    #[test]
    fn test_provider_status_serialization() {
        let healthy = serde_json::to_string(&ProviderStatus::Healthy).unwrap();
        assert!(healthy.contains("Healthy"));

        let degraded = serde_json::to_string(&ProviderStatus::Degraded).unwrap();
        assert!(degraded.contains("Degraded"));

        let error = serde_json::to_string(&ProviderStatus::Error).unwrap();
        assert!(error.contains("Error"));

        let unknown = serde_json::to_string(&ProviderStatus::Unknown).unwrap();
        assert!(unknown.contains("Unknown"));
    }
}
