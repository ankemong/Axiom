use std::path::{Path, PathBuf};

/// Get the application data directory for the current platform
pub fn get_app_data_dir() -> PathBuf {
    // TODO: Use dirs crate for cross-platform support
    // Windows: %APPDATA%\axiom
    // macOS: ~/Library/Application Support/axiom
    // Linux: ~/.local/share/axiom
    PathBuf::from("axiom")
}

/// Get the data directory for storing app data
pub fn get_data_dir() -> PathBuf {
    get_app_data_dir()
}

/// Get the database file path
pub fn get_db_path() -> PathBuf {
    let mut dir = get_app_data_dir();
    dir.push("axiom.db");
    dir
}

/// Normalize a path, resolving . and .. components
pub fn normalize_path(path: &Path) -> PathBuf {
    // TODO: Use path-clean or similar crate
    path.to_path_buf()
}
