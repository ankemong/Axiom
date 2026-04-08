use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::State;

use crate::state::AppState;
use crate::security::path_validator;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContent {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub is_directory: bool,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub file_path: String,
    pub line_number: usize,
    pub line_content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffResult {
    pub old_path: String,
    pub new_path: String,
    pub hunks: Vec<DiffHunk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: usize,
    pub new_start: usize,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub content: String,
    pub line_number: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

/// Read a file within the workspace
#[tauri::command]
pub async fn read_file(
    path: String,
    workspace: String,
    _state: State<'_, AppState>,
) -> Result<FileContent, String> {
    let path_buf = PathBuf::from(&path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_path = path_validator::validate_path(&path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    if path_validator::is_sensitive_path(&resolved_path) {
        return Err("Access to sensitive files is restricted".to_string());
    }

    let content = fs::read_to_string(&resolved_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    Ok(FileContent {
        path: path.clone(),
        content,
    })
}

/// List files in a directory with metadata
#[tauri::command]
pub async fn list_files(
    path: String,
    workspace: String,
    _state: State<'_, AppState>,
) -> Result<Vec<FileInfo>, String> {
    let path_buf = PathBuf::from(&path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_path = path_validator::validate_path(&path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    let entries = fs::read_dir(&resolved_path)
        .map_err(|e| format!("Failed to read directory: {}", e))?;

    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;
        let metadata = entry.metadata()
            .map_err(|e| format!("Failed to read metadata: {}", e))?;
        let name = entry.file_name().to_string_lossy().to_string();
        let entry_path = resolved_path.join(&name);

        files.push(FileInfo {
            name,
            path: entry_path.to_string_lossy().to_string(),
            is_directory: metadata.is_dir(),
            size: if metadata.is_file() { Some(metadata.len()) } else { None },
        });
    }

    files.sort_by(|a, b| {
        // Directories first, then alphabetically
        match (a.is_directory, b.is_directory) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    Ok(files)
}

/// Write content to a file
#[tauri::command]
pub async fn write_file(
    path: String,
    workspace: String,
    content: String,
    _state: State<'_, AppState>,
) -> Result<bool, String> {
    let path_buf = PathBuf::from(&path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_path = path_validator::validate_path(&path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    if path_validator::is_sensitive_path(&resolved_path) {
        return Err("Writing to sensitive files is restricted".to_string());
    }

    if let Some(parent) = resolved_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }

    fs::write(&resolved_path, content)
        .map_err(|e| format!("Failed to write file: {}", e))?;

    Ok(true)
}

/// Search for text within files in a directory
#[tauri::command]
pub async fn search_files(
    path: String,
    workspace: String,
    query: String,
    _state: State<'_, AppState>,
) -> Result<Vec<SearchResult>, String> {
    let path_buf = PathBuf::from(&path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_path = path_validator::validate_path(&path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    let mut results = Vec::new();
    search_directory(&resolved_path, &workspace_buf, &query, &mut results)
        .map_err(|e| format!("Search failed: {}", e))?;

    Ok(results)
}

/// Generate a diff between old and new content
#[tauri::command]
pub async fn generate_diff(
    old_content: String,
    new_content: String,
    _state: State<'_, AppState>,
) -> Result<DiffResult, String> {
    let hunks = compute_unified_diff(&old_content, &new_content);
    Ok(DiffResult {
        old_path: "a/file".to_string(),
        new_path: "b/file".to_string(),
        hunks,
    })
}

// --- Internal helpers ---

fn search_directory(
    dir_path: &PathBuf,
    workspace: &PathBuf,
    query: &str,
    results: &mut Vec<SearchResult>,
) -> Result<()> {
    let entries = fs::read_dir(dir_path)?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // Skip hidden files and directories
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') {
                continue;
            }
        }

        // Skip binary files and large files
        if let Ok(metadata) = entry.metadata() {
            if metadata.is_file() && metadata.len() > 1024 * 1024 {
                continue; // Skip files > 1MB
            }
        }

        if path.is_dir() {
            search_directory(&path, workspace, query, results)?;
        } else if path.is_file() {
            if let Ok(content) = fs::read_to_string(&path) {
                for (line_num, line) in content.lines().enumerate() {
                    if line.to_lowercase().contains(&query.to_lowercase()) {
                        let rel_path = path.strip_prefix(workspace)
                            .unwrap_or(&path)
                            .to_string_lossy()
                            .to_string();
                        results.push(SearchResult {
                            file_path: rel_path,
                            line_number: line_num + 1,
                            line_content: line.to_string(),
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

fn compute_unified_diff(old_content: &str, new_content: &str) -> Vec<DiffHunk> {
    let old_lines: Vec<&str> = old_content.lines().collect();
    let new_lines: Vec<&str> = new_content.lines().collect();

    // Simple LCS-based diff
    let lcs = longest_common_subsequence(&old_lines, &new_lines);
    let mut hunks = Vec::new();
    let mut current_hunk_lines: Vec<DiffLine> = Vec::new();
    let mut old_start = 1;
    let mut new_start = 1;
    let mut old_pos = 0;
    let mut new_pos = 0;
    let mut lcs_pos = 0;

    while old_pos < old_lines.len() || new_pos < new_lines.len() {
        if lcs_pos < lcs.len()
            && old_pos < old_lines.len()
            && old_lines[old_pos] == lcs[lcs_pos]
        {
            // Context line
            if !current_hunk_lines.is_empty() || lcs_pos > 0 {
                current_hunk_lines.push(DiffLine {
                    kind: DiffLineKind::Context,
                    content: old_lines[old_pos].to_string(),
                    line_number: old_pos + 1,
                });
            }
            old_pos += 1;
            new_pos += 1;
            lcs_pos += 1;
        } else if new_pos < new_lines.len()
            && (lcs_pos >= lcs.len() || new_lines[new_pos] != lcs[lcs_pos])
        {
            // Check if this is an added line
            let mut found_in_old = false;
            for i in old_pos..old_lines.len() {
                if old_lines[i] == new_lines[new_pos] {
                    found_in_old = true;
                    break;
                }
            }
            if !found_in_old || lcs_pos >= lcs.len() {
                current_hunk_lines.push(DiffLine {
                    kind: DiffLineKind::Added,
                    content: new_lines[new_pos].to_string(),
                    line_number: new_pos + 1,
                });
                new_pos += 1;
            } else {
                current_hunk_lines.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    content: old_lines[old_pos].to_string(),
                    line_number: old_pos + 1,
                });
                old_pos += 1;
            }
        } else {
            current_hunk_lines.push(DiffLine {
                kind: DiffLineKind::Removed,
                content: old_lines[old_pos].to_string(),
                line_number: old_pos + 1,
            });
            old_pos += 1;
        }
    }

    if !current_hunk_lines.is_empty() {
        hunks.push(DiffHunk {
            old_start,
            new_start,
            lines: current_hunk_lines,
        });
    }

    hunks
}

fn longest_common_subsequence<'a>(
    a: &[&'a str],
    b: &[&'a str],
) -> Vec<&'a str> {
    let m = a.len();
    let n = b.len();

    // For large inputs, use a simplified approach
    if m > 500 || n > 500 {
        return simple_diff(a, b);
    }

    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    for i in 1..=m {
        for j in 1..=n {
            if a[i - 1] == b[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }

    // Backtrack
    let mut result = Vec::new();
    let mut i = m;
    let mut j = n;
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            result.push(a[i - 1]);
            i -= 1;
            j -= 1;
        } else if dp[i - 1][j] > dp[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    result.reverse();
    result
}

fn simple_diff<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<&'a str> {
    // Simple approach: find matching lines in order
    let mut result = Vec::new();
    let mut b_pos = 0;
    for line in a {
        for j in b_pos..b.len() {
            if b[j] == *line {
                result.push(*line);
                b_pos = j + 1;
                break;
            }
        }
    }
    result
}

/// Create a new file or directory within the workspace
#[tauri::command]
pub async fn create_file(
    path: String,
    workspace: String,
    is_directory: bool,
    _state: State<'_, AppState>,
) -> Result<bool, String> {
    let path_buf = PathBuf::from(&path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_path = path_validator::validate_path(&path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    if is_directory {
        fs::create_dir_all(&resolved_path)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    } else {
        if let Some(parent) = resolved_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create parent directory: {}", e))?;
        }
        fs::write(&resolved_path, "")
            .map_err(|e| format!("Failed to create file: {}", e))?;
    }

    Ok(true)
}

/// Delete a file or directory within the workspace
#[tauri::command]
pub async fn delete_file(
    path: String,
    workspace: String,
    _state: State<'_, AppState>,
) -> Result<bool, String> {
    let path_buf = PathBuf::from(&path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_path = path_validator::validate_path(&path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    if path_validator::is_sensitive_path(&resolved_path) {
        return Err("Cannot delete sensitive files".to_string());
    }

    if resolved_path.is_dir() {
        fs::remove_dir_all(&resolved_path)
            .map_err(|e| format!("Failed to delete directory: {}", e))?;
    } else {
        fs::remove_file(&resolved_path)
            .map_err(|e| format!("Failed to delete file: {}", e))?;
    }

    Ok(true)
}

/// Rename a file or directory within the workspace
#[tauri::command]
pub async fn rename_file(
    old_path: String,
    new_path: String,
    workspace: String,
    _state: State<'_, AppState>,
) -> Result<bool, String> {
    let old_path_buf = PathBuf::from(&old_path);
    let new_path_buf = PathBuf::from(&new_path);
    let workspace_buf = PathBuf::from(&workspace);

    let resolved_old = path_validator::validate_path(&old_path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;
    let resolved_new = path_validator::validate_path(&new_path_buf, &workspace_buf)
        .map_err(|e| e.to_string())?;

    if path_validator::is_sensitive_path(&resolved_old) {
        return Err("Cannot rename sensitive files".to_string());
    }

    fs::rename(&resolved_old, &resolved_new)
        .map_err(|e| format!("Failed to rename: {}", e))?;

    Ok(true)
}

/// Copy a file path to clipboard (returns the path string for frontend clipboard handling)
#[tauri::command]
pub async fn copy_file_path(
    path: String,
    _workspace: String,
    _state: State<'_, AppState>,
) -> Result<String, String> {
    Ok(path)
}
