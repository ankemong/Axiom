//! Workspace IPC commands.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::State;

use crate::state::AppState;
use crate::workspace::{WorkspaceService, FileTree, FileMetadata};

/// Workspace state managed by the application.
#[derive(Default)]
pub struct WorkspaceState {
    /// Active workspace service (if any)
    service: Option<WorkspaceService>,
}

/// Response for workspace tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceTreeResponse {
    /// The file tree
    pub tree: FileTree,
}

/// Response for file metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadataResponse {
    /// The metadata (if found)
    pub metadata: Option<FileMetadata>,
}

/// Initialize a workspace for the given path.
#[tauri::command]
pub async fn init_workspace(
    workspace_path: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let path = PathBuf::from(&workspace_path);

    // Validate the path exists
    if !path.exists() {
        return Err(format!("Workspace path does not exist: {}", workspace_path));
    }

    if !path.is_dir() {
        return Err(format!("Workspace path is not a directory: {}", workspace_path));
    }

    // For now, we'll create a temporary workspace service
    // In a full implementation, this would be stored in AppState
    let mut workspace = WorkspaceService::new(path);

    workspace.initialize()
        .await
        .map_err(|e| format!("Failed to initialize workspace: {}", e))?;

    // TODO: Store workspace in AppState for reuse

    Ok(true)
}

/// Get the file tree for the current workspace.
#[tauri::command]
pub async fn get_workspace_tree(
    workspace_path: String,
    _state: State<'_, AppState>,
) -> Result<FileTree, String> {
    let path = PathBuf::from(&workspace_path);

    // Create a temporary workspace service for now
    let mut workspace = WorkspaceService::new(path);

    workspace.initialize()
        .await
        .map_err(|e| format!("Failed to initialize workspace: {}", e))?;

    let tree = workspace.get_tree().await;

    Ok(tree)
}

/// Get metadata for a specific file.
#[tauri::command]
pub async fn get_file_metadata(
    file_path: String,
    workspace_path: String,
    _state: State<'_, AppState>,
) -> Result<Option<FileMetadata>, String> {
    let workspace_root = PathBuf::from(&workspace_path);
    let file = PathBuf::from(&file_path);

    let mut workspace = WorkspaceService::new(workspace_root);

    workspace.initialize()
        .await
        .map_err(|e| format!("Failed to initialize workspace: {}", e))?;

    Ok(workspace.get_metadata(&file).await)
}

/// Check if a path exists in the workspace.
#[tauri::command]
pub async fn path_exists_in_workspace(
    path: String,
    workspace_path: String,
    _state: State<'_, AppState>,
) -> Result<bool, String> {
    let workspace_root = PathBuf::from(&workspace_path);
    let check_path = PathBuf::from(&path);

    let mut workspace = WorkspaceService::new(workspace_root);

    workspace.initialize()
        .await
        .map_err(|e| format!("Failed to initialize workspace: {}", e))?;

    Ok(workspace.exists(&check_path).await)
}
