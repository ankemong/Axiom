use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Validate that a path is within the workspace directory
pub fn validate_path(path: &Path, workspace: &Path) -> Result<PathBuf> {
    // TODO: Implement path validation
    // - Resolve symlinks
    // - Normalize path
    // - Check path is within workspace
    let resolved = path.canonicalize().context("Failed to resolve path")?;
    let workspace_resolved = workspace
        .canonicalize()
        .context("Failed to resolve workspace")?;

    if !resolved.starts_with(&workspace_resolved) {
        anyhow::bail!(
            "Path '{}' is outside workspace '{}'",
            path.display(),
            workspace.display()
        );
    }

    Ok(resolved)
}

/// Check if a path accesses sensitive files
pub fn is_sensitive_path(path: &Path) -> bool {
    let filename = path.file_name().and_then(|n| n.to_str());
    match filename {
        Some(".env" | ".env.local" | ".env.production" | "credentials" | ".netrc") => true,
        Some(name) if name.ends_with(".pem") || name.ends_with(".key") => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sensitive_path_detection() {
        assert!(is_sensitive_path(Path::new(".env")));
        assert!(is_sensitive_path(Path::new("server.key")));
        assert!(!is_sensitive_path(Path::new("main.rs")));
    }
}
