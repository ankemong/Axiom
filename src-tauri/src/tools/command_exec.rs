use anyhow::{Context, Result};
use std::path::Path;
use shell_words;

/// Execute shell commands
pub struct CommandExec {
    workspace_path: Option<std::path::PathBuf>,
}

impl CommandExec {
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

    pub fn execute(&self, command: &str, cwd: &Path) -> Result<String> {
        let args = shell_words::split(command)
            .with_context(|| format!("Failed to parse command: {}", command))?;

        if args.is_empty() {
            anyhow::bail!("Command cannot be empty");
        }

        let (cmd, cmd_args) = args.split_first().unwrap();

        let mut cmd_builder = std::process::Command::new(cmd);
        cmd_builder.args(cmd_args);

        if let Some(workspace) = &self.workspace_path {
            let validated_cwd = if cwd.is_absolute() {
                crate::security::path_validator::validate_path(cwd, workspace)?
            } else {
                let full_cwd = workspace.join(cwd);
                crate::security::path_validator::validate_path(&full_cwd, workspace)?
            };
            cmd_builder.current_dir(validated_cwd);
        } else {
            cmd_builder.current_dir(cwd);
        }

        let output = cmd_builder
            .output()
            .with_context(|| format!("Failed to execute command: {}", command))?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if !output.status.success() {
            let mut error_msg = format!("Command failed with exit code: {:?}", output.status.code());
            if !stderr.is_empty() {
                error_msg.push_str(&format!("\nstderr: {}", stderr));
            }
            anyhow::bail!("{}", error_msg);
        }

        Ok(stdout)
    }
}

impl Default for CommandExec {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_command_exec_creation() {
        let exec = CommandExec::new();
        assert!(exec.workspace_path.is_none());
    }

    #[test]
    fn test_execute_simple_command() {
        let temp_dir = tempdir().unwrap();
        
        let exec = CommandExec::with_workspace(temp_dir.path().to_path_buf());
        
        #[cfg(windows)]
        let result = exec.execute("echo hello", temp_dir.path()).unwrap();
        #[cfg(not(windows))]
        let result = exec.execute("echo hello", temp_dir.path()).unwrap();
        
        assert!(result.contains("hello"));
    }
}
