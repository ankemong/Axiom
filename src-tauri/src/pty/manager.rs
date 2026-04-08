use anyhow::{Context, Result};
use std::path::Path;
use tauri::Emitter;

/// Execute a one-shot command (non-interactive) and return output
pub async fn execute_command(
    cmd: &str,
    cwd: &Path,
    app_handle: &tauri::AppHandle,
    session_id: &str,
) -> Result<i32> {
    use std::process::Stdio;
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::process::Command;

    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let arg = if cfg!(windows) { "/C" } else { "-c" };

    let mut child = Command::new(shell)
        .arg(arg)
        .arg(cmd)
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn command")?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    // Stream stdout
    if let Some(stdout) = stdout {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let handle = app_handle.clone();
        let sid = session_id.to_string();
        tokio::spawn(async move {
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) => break,
                    Ok(_) => {
                        let _ = handle.emit("command_output", serde_json::json!({
                            "session_id": sid,
                            "output": line,
                            "stream": "stdout"
                        }));
                    }
                    Err(_) => break,
                }
            }
        });
    }

    // Stream stderr
    if let Some(stderr) = stderr {
        let mut reader = BufReader::new(stderr);
        let mut line = String::new();
        let handle = app_handle.clone();
        let sid = session_id.to_string();
        tokio::spawn(async move {
            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) => break,
                    Ok(_) => {
                        let _ = handle.emit("command_output", serde_json::json!({
                            "session_id": sid,
                            "output": line,
                            "stream": "stderr"
                        }));
                    }
                    Err(_) => break,
                }
            }
        });
    }

    let status = child.wait().await.context("Failed to wait for command")?;
    let exit_code = status.code().unwrap_or(-1);

    // Emit completion
    let _ = app_handle.emit("command_complete", serde_json::json!({
        "session_id": session_id,
        "exit_code": exit_code
    }));

    Ok(exit_code)
}
