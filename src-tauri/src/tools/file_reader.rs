use anyhow::{Context, Result};
use std::path::Path;

use crate::security::path_validator::{validate_path, is_sensitive_path};

/// Read file content from the filesystem
pub struct FileReader {
    workspace_path: Option<std::path::PathBuf>,
}

impl FileReader {
    pub fn new() -> Self {
        Self {
            workspace_path: None,
        }
    }

    pub fn with_workspace(workspace_path: std::path::PathBuf) -> Self {
        Self {
            workspace_path: Some(workspace_path),
        }
    }

    pub fn read(&self, path: &Path) -> Result<String> {
        let validated_path = if let Some(workspace) = &self.workspace_path {
            validate_path(path, workspace)?
        } else {
            path.to_path_buf()
        };

        if is_sensitive_path(&validated_path) {
            anyhow::bail!("Access to sensitive files is restricted: {}", path.display());
        }

        let content = std::fs::read_to_string(&validated_path)
            .with_context(|| format!("Failed to read file: {}", validated_path.display()))?;

        Ok(content)
    }
}

impl Default for FileReader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_file_reader_creation() {
        let reader = FileReader::new();
        assert!(reader.workspace_path.is_none());
    }

    #[test]
    fn test_read_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        
        std::fs::write(&file_path, "Hello, world!").unwrap();
        
        let reader = FileReader::with_workspace(temp_dir.path().to_path_buf());
        let content = reader.read(&file_path).unwrap();
        assert_eq!(content, "Hello, world!");
    }

    #[test]
    fn test_sensitive_file_blocked() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join(".env");
        
        std::fs::write(&file_path, "SECRET=123").unwrap();
        
        let reader = FileReader::with_workspace(temp_dir.path().to_path_buf());
        let result = reader.read(&file_path);
        assert!(result.is_err());
    }
}
