use std::path::Path;
use tauri::State;

use crate::mobile_preview::detector::{self, ProjectStatus};
use crate::mobile_preview::qr;
use crate::mobile_preview::state::PreviewState;
use crate::state::AppState;

/// 预览会话信息返回结构
#[derive(Debug, serde::Serialize)]
pub struct PreviewSessionInfo {
    pub session_id: String,
    pub port: u16,
}

/// 预览日志返回结构
#[derive(Debug, serde::Serialize)]
pub struct PreviewLogResponse {
    pub logs: Vec<crate::mobile_preview::runtime::PreviewLog>,
}

/// 检测工作区是否包含移动项目
#[tauri::command]
pub async fn detect_mobile_project(
    workspace: String,
) -> Result<ProjectStatus, String> {
    Ok(detector::detect_project(Path::new(&workspace)))
}

/// 启动移动预览会话
///
/// 流程：
/// 1. 验证项目目录有效性
/// 2. 从 AppState 获取 PreviewManager
/// 3. 创建新预览会话并启动 Expo Dev Server
#[tauri::command]
pub async fn start_preview(
    project_root: String,
    port: Option<u16>,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<PreviewSessionInfo, String> {
    let port = port.unwrap_or(19000);
    let project_path = Path::new(&project_root);

    // 验证项目目录
    if !project_path.exists() {
        return Err(format!("Project directory not found: {}", project_root));
    }

    // 预检测项目状态
    let status = detector::detect_project(project_path);
    match &status {
        ProjectStatus::ExpoReady { sdk_version, .. } => {
            log::info!("Starting Expo preview with SDK {}", sdk_version);
        }
        ProjectStatus::ExpoMissingDeps { missing } => {
            return Err(format!("Missing Expo dependencies: {:?}", missing));
        }
        ProjectStatus::ExpoUnsupportedSdk { version, min_supported } => {
            return Err(format!("Unsupported Expo SDK version: {} (minimum: {})", version, min_supported));
        }
        ProjectStatus::NoMobileProject => {
            return Err("No mobile project detected. Ensure app.json and expo dependency exist.".to_string());
        }
        ProjectStatus::Error { message } => {
            return Err(format!("Error detecting project: {}", message));
        }
    }

    // 从 AppState 获取 PreviewManager 并创建会话
    let runtime = {
        let mut manager = state.preview_manager.lock()
            .map_err(|e| format!("Failed to lock preview manager: {}", e))?;

        // 检查是否已有活跃会话
        if manager.has_active_sessions() {
            return Err("A preview session is already active. Stop it first before starting a new one.".to_string());
        }

        manager.create_session(port, app.clone())
    };

    // 启动 Expo Dev Server（现在 runtime 已从锁中取出）
    runtime.start(project_path).await?;

    log::info!("Started preview session {} on port {}", runtime.session.id, port);

    Ok(PreviewSessionInfo {
        session_id: runtime.session.id.clone(),
        port,
    })
}

/// 停止移动预览会话
#[tauri::command]
pub async fn stop_preview(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let session = {
        let manager = state.preview_manager.lock()
            .map_err(|e| format!("Failed to lock preview manager: {}", e))?;

        manager.get_session(&session_id)
            .ok_or_else(|| format!("Preview session not found: {}", session_id))?
            .clone()
    };

    session.stop().await?;

    // 从管理器中移除
    let mut manager = state.preview_manager.lock()
        .map_err(|e| format!("Failed to lock preview manager: {}", e))?;
    manager.remove_session(&session_id);

    log::info!("Stopped preview session {}", session_id);
    Ok(())
}

/// 获取当前预览状态
#[tauri::command]
pub async fn get_preview_status(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<PreviewState, String> {
    let manager = state.preview_manager.lock()
        .map_err(|e| format!("Failed to lock preview manager: {}", e))?;

    let session = manager.get_session(&session_id)
        .ok_or_else(|| format!("Preview session not found: {}", session_id))?;

    Ok(session.get_state())
}

/// 获取预览会话的日志缓冲区内容
#[tauri::command]
pub async fn get_preview_logs(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<PreviewLogResponse, String> {
    let session = {
        let manager = state.preview_manager.lock()
            .map_err(|e| format!("Failed to lock preview manager: {}", e))?;

        manager.get_session(&session_id)
            .ok_or_else(|| format!("Preview session not found: {}", session_id))?
            .clone()
    };

    let logs = session.get_logs().await;
    Ok(PreviewLogResponse { logs })
}

/// 为指定预览 URL 生成 QR 码
#[tauri::command]
pub async fn generate_preview_qr(
    url: String,
    _state: State<'_, AppState>,
) -> Result<String, String> {
    qr::generate_qr_base64(&url, 200)
}

/// 重启预览会话
#[tauri::command]
pub async fn restart_preview(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let session = {
        let manager = state.preview_manager.lock()
            .map_err(|e| format!("Failed to lock preview manager: {}", e))?;

        manager.get_session(&session_id)
            .ok_or_else(|| format!("Preview session not found: {}", session_id))?
            .clone()
    };

    log::info!("Restarting preview session {}", session_id);
    session.restart().await?;

    Ok(())
}
