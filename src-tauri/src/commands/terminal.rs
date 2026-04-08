use tauri::{State, Emitter};
use uuid::Uuid;

use crate::pty::manager::execute_command as execute_command_in_pty;
use crate::security::command_checker;
use crate::state::AppState;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CommandResult {
    pub session_id: String,
    pub exit_code: Option<i32>,
}

/// Execute a command with streaming output via Tauri events
#[tauri::command]
pub async fn execute_command(
    cmd: String,
    cwd: String,
    _state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<CommandResult, String> {
    // Check for dangerous commands
    if command_checker::is_dangerous_command(&cmd) {
        if let Some(risk_note) = command_checker::get_risk_description(&cmd) {
            return Err(format!("Dangerous command detected: {}", risk_note));
        }
        return Err("Dangerous command detected".to_string());
    }

    let session_id = Uuid::new_v4().to_string();
    let cwd_path = std::path::PathBuf::from(&cwd);

    // Emit session started
    let _ = app.emit("command_started", serde_json::json!({
        "session_id": session_id,
        "command": cmd
    }));

    // Execute command with streaming output
    let exit_code = execute_command_in_pty(&cmd, &cwd_path, &app, &session_id)
        .await
        .map_err(|e| format!("Command execution failed: {}", e))?;

    Ok(CommandResult {
        session_id,
        exit_code: Some(exit_code),
    })
}

/// Cancel a running command session
#[tauri::command]
pub async fn cancel_command(
    session_id: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<bool, String> {
    log::info!("Cancelling command session: {}", session_id);

    // Try to cancel via PTY terminal manager
    let _ = state.terminal_manager.cancel_session(&session_id);

    // Emit cancellation event to frontend so UI can update
    let _ = app.emit("command_cancelled", serde_json::json!({
        "session_id": session_id
    }));

    Ok(true)
}

/// Create a new interactive PTY terminal session
#[tauri::command]
pub async fn create_terminal_session(
    cwd: String,
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let session_id = Uuid::new_v4().to_string();

    state
        .terminal_manager
        .create_session(session_id.clone(), cwd.clone(), &app)
        .map_err(|e| format!("Failed to create PTY session: {}", e))?;

    let _ = app.emit("command_started", serde_json::json!({
        "session_id": session_id,
        "command": "interactive-shell",
        "cwd": cwd
    }));

    Ok(session_id)
}

/// Write input to an interactive terminal session
#[tauri::command]
pub async fn write_terminal_input(
    session_id: String,
    input: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .terminal_manager
        .write_input(&session_id, &input)
        .map_err(|e| format!("Failed to write to terminal: {}", e))
}

/// Resize an interactive terminal session
#[tauri::command]
pub async fn resize_terminal(
    session_id: String,
    cols: u16,
    rows: u16,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .terminal_manager
        .resize(&session_id, cols, rows)
        .map_err(|e| format!("Failed to resize terminal: {}", e))
}

/// Close an interactive terminal session
#[tauri::command]
pub async fn close_terminal_session(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .terminal_manager
        .close_session(&session_id)
        .map_err(|e| format!("Failed to close terminal: {}", e))
}
