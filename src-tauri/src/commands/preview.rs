use crate::preview::{DeviceInfo, HealthCheck, OrchestratorSession, PreviewLogEntry, PreviewTarget};
use crate::state::AppState;
use std::path::PathBuf;
use tauri::State;

/// Create a new preview session
#[tauri::command]
pub async fn create_preview_session(
    state: State<'_, AppState>,
    target: String,
    port: Option<u16>,
    project_root: String,
) -> Result<String, String> {
    let target = match target.as_str() {
        "web" => PreviewTarget::Web,
        "ios" => PreviewTarget::Ios,
        "android" => PreviewTarget::Android,
        _ => return Err(format!("Unknown preview target: {}", target)),
    };

    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator
        .create_session(target, port, PathBuf::from(project_root))
        .await
}

/// Start a preview session
#[tauri::command]
pub async fn start_preview_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.start_session(&session_id).await
}

/// Stop a preview session
#[tauri::command]
pub async fn stop_preview_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.stop_session(&session_id).await
}

/// Restart a preview session
#[tauri::command]
pub async fn restart_preview_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.restart_session(&session_id).await
}

/// Remove a preview session
#[tauri::command]
pub async fn remove_preview_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.remove_session(&session_id).await
}

/// Get a specific preview session
#[tauri::command]
pub async fn get_preview_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<Option<OrchestratorSession>, String> {
    let orchestrator = state.preview_orchestrator.read().await;
    Ok(orchestrator.get_session(&session_id).await)
}

/// List all preview sessions
#[tauri::command]
pub async fn list_preview_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<OrchestratorSession>, String> {
    let orchestrator = state.preview_orchestrator.read().await;
    Ok(orchestrator.list_sessions().await)
}

/// Get logs for a preview session
#[tauri::command]
pub async fn get_preview_session_logs(
    state: State<'_, AppState>,
    session_id: String,
    limit: Option<usize>,
) -> Result<Vec<PreviewLogEntry>, String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.get_session_logs(&session_id, limit).await
}

/// Check health of a preview session
#[tauri::command]
pub async fn check_preview_health(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<HealthCheck, String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.check_session_health(&session_id).await
}

/// Refresh connected devices list
#[tauri::command]
pub async fn refresh_preview_devices(
    state: State<'_, AppState>,
) -> Result<Vec<DeviceInfo>, String> {
    let orchestrator = state.preview_orchestrator.read().await;
    orchestrator.refresh_devices().await
}

/// Get connected devices
#[tauri::command]
pub async fn get_preview_devices(state: State<'_, AppState>) -> Result<Vec<DeviceInfo>, String> {
    let orchestrator = state.preview_orchestrator.read().await;
    Ok(orchestrator.get_devices().await)
}
