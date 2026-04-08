//! Symbol IPC commands.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::State;

use crate::state::AppState;
use crate::symbols::{SymbolService, Symbol, SymbolLocation, SymbolReference};

/// Symbol search response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolSearchResponse {
    pub symbols: Vec<Symbol>,
}

/// Symbol location response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolLocationResponse {
    pub location: Option<SymbolLocation>,
}

/// References response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferencesResponse {
    pub references: Vec<SymbolReference>,
}

/// Index symbols in a file.
#[tauri::command]
pub async fn index_file_symbols(
    file_path: String,
    content: String,
    _state: State<'_, AppState>,
) -> Result<Vec<Symbol>, String> {
    let path = PathBuf::from(&file_path);
    let service = SymbolService::new();

    service.index_file(&path, &content)
        .await
        .map_err(|e| format!("Failed to index file: {}", e))?;

    Ok(service.get_file_symbols(&path).await)
}

/// Search for symbols by name.
#[tauri::command]
pub async fn search_symbols(
    query: String,
    _state: State<'_, AppState>,
) -> Result<Vec<Symbol>, String> {
    let service = SymbolService::new();
    Ok(service.search_symbols(&query).await)
}

/// Go to definition.
#[tauri::command]
pub async fn goto_definition(
    file_path: String,
    line: usize,
    column: usize,
    _state: State<'_, AppState>,
) -> Result<Option<SymbolLocation>, String> {
    let path = PathBuf::from(&file_path);
    let location = SymbolLocation::new(path, line, column, line, column);

    let service = SymbolService::new();
    Ok(service.goto_definition(&location).await)
}

/// Find all references.
#[tauri::command]
pub async fn find_references(
    file_path: String,
    line: usize,
    column: usize,
    _state: State<'_, AppState>,
) -> Result<Vec<SymbolReference>, String> {
    let path = PathBuf::from(&file_path);
    let location = SymbolLocation::new(path, line, column, line, column);

    let service = SymbolService::new();
    Ok(service.find_references(&location).await)
}

/// Get symbols in a file.
#[tauri::command]
pub async fn get_file_symbols(
    file_path: String,
    content: String,
    _state: State<'_, AppState>,
) -> Result<Vec<Symbol>, String> {
    let path = PathBuf::from(&file_path);
    let service = SymbolService::new();

    service.index_file(&path, &content)
        .await
        .map_err(|e| format!("Failed to index file: {}", e))?;

    Ok(service.get_file_symbols(&path).await)
}
