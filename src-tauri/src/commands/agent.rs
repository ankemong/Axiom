use anyhow::Result;
use std::sync::Arc;
use tauri::{State, Emitter};

use crate::providers::provider_trait::ChatMessage;
use crate::state::AppState;

/// Send a user message to the agent and start a conversation turn
#[tauri::command]
pub async fn send_agent_message(
    conversation_id: String,
    messages: Vec<ChatMessage>,
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    // Get runtime manager Arc before any await to avoid MutexGuard across await
    let runtime_manager = {
        let guard = state.runtime_manager.lock().unwrap();
        guard
            .as_ref()
            .ok_or_else(|| "Runtime manager not initialized".to_string())?
            .clone()
    };

    let result = runtime_manager
        .run_turn(&conversation_id, messages, &app_handle, &state)
        .await;

    if let Err(e) = result {
        let _ = app_handle.emit("agent_event", serde_json::json!({
            "conversation_id": conversation_id,
            "event": {
                "type": "error",
                "message": format!("Agent execution failed: {}", e)
            }
        }));
        return Err(format!("Agent execution failed: {}", e));
    }

    Ok(())
}

/// Cancel the current agent turn
#[tauri::command]
pub async fn cancel_agent_turn(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    // Get runtime manager Arc before any await to avoid MutexGuard across await
    let runtime_manager = {
        let guard = state.runtime_manager.lock().unwrap();
        guard
            .as_ref()
            .ok_or_else(|| "Runtime manager not initialized".to_string())?
            .clone()
    };

    Ok(runtime_manager.cancel_turn(&conversation_id).await)
}

/// Clear runtime for a conversation
#[tauri::command]
pub async fn clear_agent_runtime(
    conversation_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Get runtime manager Arc before any await to avoid MutexGuard across await
    let runtime_manager = {
        let guard = state.runtime_manager.lock().unwrap();
        guard
            .as_ref()
            .ok_or_else(|| "Runtime manager not initialized".to_string())?
            .clone()
    };

    runtime_manager.remove_runtime(&conversation_id).await;
    Ok(())
}
