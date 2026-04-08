use crate::git::*;
use crate::AppState;
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
pub async fn git_open(
    path: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<GitRepoInfo, String> {
    let mut app_state = state.lock().map_err(|e| e.to_string())?;
    let mut git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.open(std::path::Path::new(&path))
        .map_err(|e| e.to_string())?;
    
    git_manager.get_info().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_get_info(
    state: State<'_, Mutex<AppState>>,
) -> Result<GitRepoInfo, String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.get_info().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_get_status(
    state: State<'_, Mutex<AppState>>,
) -> Result<GitStatus, String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.get_status().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_get_diff(
    path: Option<String>,
    staged: bool,
    state: State<'_, Mutex<AppState>>,
) -> Result<Vec<GitDiff>, String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.get_diff(path.as_deref(), staged)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_stage(
    paths: Vec<String>,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    
    git_manager.stage(&path_refs).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_unstage(
    paths: Vec<String>,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    
    git_manager.unstage(&path_refs).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_commit(
    message: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<String, String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.commit(&message).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_get_branches(
    state: State<'_, Mutex<AppState>>,
) -> Result<Vec<GitBranch>, String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.get_branches().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_checkout_branch(
    branch_name: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.checkout_branch(&branch_name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_create_branch(
    branch_name: String,
    checkout: bool,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.create_branch(&branch_name, checkout)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_get_history(
    limit: Option<usize>,
    state: State<'_, Mutex<AppState>>,
) -> Result<Vec<GitCommit>, String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;
    let git_manager = app_state.git_manager.lock().map_err(|e| e.to_string())?;
    
    git_manager.get_history(limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}