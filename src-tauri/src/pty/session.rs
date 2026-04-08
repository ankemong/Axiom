use anyhow::{Context, Result};
use portable_pty::{ChildKiller, CommandBuilder, ExitStatus, MasterPty, PtySize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::Emitter;
use tokio::sync::mpsc;

/// Represents an interactive terminal session
pub struct TerminalSession {
    pub id: String,
    pub cwd: String,
    pub writer: Arc<Mutex<Box<dyn std::io::Write + Send>>>,
    pub child: Arc<Mutex<Box<dyn portable_pty::Child + Send>>>,
    pub pty_pair: Arc<Mutex<Box<dyn MasterPty + Send>>>,
}

/// Manager for interactive PTY terminal sessions
pub struct TerminalManager {
    sessions: Arc<Mutex<HashMap<String, TerminalSession>>>,
}

impl TerminalManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Create a new interactive PTY session
    pub fn create_session(
        &self,
        session_id: String,
        cwd: String,
        app_handle: &tauri::AppHandle,
    ) -> Result<String> {
        use portable_pty::PtySystem;

        let cols = 80u16;
        let rows = 24u16;

        let pty_system = portable_pty::native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: rows.into(),
                cols: cols.into(),
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("Failed to open PTY")?;

        let mut cmd = CommandBuilder::new(if cfg!(windows) {
            "cmd.exe"
        } else {
            "/bin/bash"
        });
        cmd.cwd(&cwd);

        let mut child = pair
            .slave
            .spawn_command(cmd)
            .context("Failed to spawn shell in PTY")?;

        let writer = pair
            .master
            .take_writer()
            .context("Failed to get PTY writer")?;

        let session = TerminalSession {
            id: session_id.clone(),
            cwd: cwd.clone(),
            writer: Arc::new(Mutex::new(writer)),
            child: Arc::new(Mutex::new(child)),
            pty_pair: Arc::new(Mutex::new(pair.master)),
        };

        let session_id_clone = session_id.clone();
        let app_handle_clone = app_handle.clone();
        let pty_pair = session.pty_pair.clone();
        let child_clone = session.child.clone();

        // Spawn reader thread for PTY output
        std::thread::spawn(move || {
            let mut reader = pty_pair
                .lock()
                .unwrap()
                .try_clone_reader()
                .expect("Failed to clone PTY reader");

            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        // Session ended
                        let _ = app_handle_clone.emit(
                            "command_complete",
                            serde_json::json!({
                                "session_id": session_id_clone,
                                "exit_code": -1
                            }),
                        );
                        break;
                    }
                    Ok(n) => {
                        let output = String::from_utf8_lossy(&buf[..n]).to_string();
                        let _ = app_handle_clone.emit(
                            "command_output",
                            serde_json::json!({
                                "session_id": session_id_clone,
                                "output": output,
                                "stream": "stdout"
                            }),
                        );
                    }
                    Err(_) => {
                        let _ = app_handle_clone.emit(
                            "command_complete",
                            serde_json::json!({
                                "session_id": session_id_clone,
                                "exit_code": -1
                            }),
                        );
                        break;
                    }
                }
            }
        });

        self.sessions
            .lock()
            .unwrap()
            .insert(session_id.clone(), session);

        log::info!("Created PTY terminal session {} in {}", session_id, cwd);
        Ok(session_id)
    }

    /// Write input to a terminal session
    pub fn write_input(&self, session_id: &str, input: &str) -> Result<bool> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.get(session_id).context("Session not found")?;

        let mut writer = session.writer.lock().unwrap();
        writer
            .write_all(input.as_bytes())
            .context("Failed to write to PTY")?;
        writer.flush().context("Failed to flush PTY writer")?;

        Ok(true)
    }

    /// Resize a terminal session
    pub fn resize(&self, session_id: &str, cols: u16, rows: u16) -> Result<bool> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.get(session_id).context("Session not found")?;

        let mut pty = session.pty_pair.lock().unwrap();
        pty.resize(PtySize {
            rows: rows.into(),
            cols: cols.into(),
            pixel_width: 0,
            pixel_height: 0,
        })
        .context("Failed to resize PTY")?;

        Ok(true)
    }

    /// Close a terminal session
    pub fn close_session(&self, session_id: &str) -> Result<bool> {
        let mut sessions = self.sessions.lock().unwrap();
        if let Some(session) = sessions.remove(session_id) {
            let mut child = session.child.lock().unwrap();
            let _ = child.kill();
            log::info!("Closed terminal session: {}", session_id);
        }
        Ok(true)
    }

    /// Cancel a running command in a session (sends Ctrl+C)
    pub fn cancel_session(&self, session_id: &str) -> Result<bool> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.get(session_id).context("Session not found")?;

        let mut writer = session.writer.lock().unwrap();
        // Send Ctrl+C
        writer.write_all(&[0x03]).context("Failed to send Ctrl+C")?;
        writer.flush().context("Failed to flush PTY writer")?;

        Ok(true)
    }
}

impl Default for TerminalManager {
    fn default() -> Self {
        Self::new()
    }
}

use std::io::Read;
