use anyhow::{Context, Result};
use std::path::Path;

use crate::security::path_validator::{validate_path, is_sensitive_path};

/// Write file content to the filesystem
pub struct FileWriter {
    workspace_path: Option<std::path::PathBuf>,
}

impl FileWriter {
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

    pub fn write(&self, path: &Path, content: &str) -> Result<()> {
        let validated_path = if let Some(workspace) = &self.workspace_path {
            validate_path(path, workspace)?
        } else {
            path.to_path_buf()
        };

        if is_sensitive_path(&validated_path) {
            anyhow::bail!("Access to sensitive files is restricted: {}", path.display());
        }

        if let Some(parent) = validated_path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create parent directory: {}", parent.display()))?;
        }

        std::fs::write(&validated_path, content)
            .with_context(|| format!("Failed to write file: {}", validated_path.display()))?;

        Ok(())
    }
}

impl Default for FileWriter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_file_writer_creation() {
        let writer = FileWriter::new();
        assert!(writer.workspace_path.is_none());
    }

    #[test]
    fn test_write_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        
        let writer = FileWriter::with_workspace(temp_dir.path().to_path_buf());
        writer.write(&file_path, "Hello, world!").unwrap();
        
        let content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "Hello, world!");
    }

    #[test]
    fn test_sensitive_file_blocked() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join(".env");
        
        let writer = FileWriter::with_workspace(temp_dir.path().to_path_buf());
        let result = writer.write(&file_path, "SECRET=123");
        assert!(result.is_err());
    }

    #[test]
    fn test_create_subdirectory() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("subdir/test.txt");
        
        let writer = FileWriter::with_workspace(temp_dir.path().to_path_buf());
        writer.write(&file_path, "Hello from subdir!").unwrap();
        
        let content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "Hello from subdir!");
    }
}
