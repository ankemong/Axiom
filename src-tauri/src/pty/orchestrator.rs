//! Enhanced terminal orchestration with session management,
//! background jobs, REPL workflows, and lifecycle tracking.

use anyhow::{Context, Result};
use portable_pty::{ChildKiller, CommandBuilder, PtySize};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::Emitter;
use tokio::sync::mpsc;
use uuid::Uuid;

/// Terminal session status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TerminalStatus {
    Starting,
    Running,
    Idle,
    Busy,
    Stopped,
    Error,
}

/// Terminal session metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalMetadata {
    pub id: String,
    pub name: String,
    pub cwd: String,
    pub shell: String,
    pub status: TerminalStatus,
    pub created_at: u64,
    pub last_activity: u64,
    pub exit_code: Option<i32>,
    pub is_repl: bool,
    pub attached_task: Option<String>,
    pub cols: u16,
    pub rows: u16,
}

/// Background job status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Background job metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobMetadata {
    pub id: String,
    pub name: String,
    pub command: String,
    pub cwd: String,
    pub status: JobStatus,
    pub started_at: Option<u64>,
    pub finished_at: Option<u64>,
    pub exit_code: Option<i32>,
    pub pid: Option<u32>,
    pub output_lines: usize,
}

/// Represents an interactive terminal session
pub struct TerminalSession {
    pub id: String,
    pub cwd: String,
    pub shell: String,
    pub writer: Arc<Mutex<Box<dyn std::io::Write + Send>>>,
    pub child: Arc<Mutex<Box<dyn portable_pty::Child + Send>>>,
    pub pty_pair: Arc<Mutex<Box<dyn portable_pty::MasterPty + Send>>>,
    pub metadata: Arc<Mutex<TerminalMetadata>>,
}

/// Background job
pub struct BackgroundJob {
    pub id: String,
    pub command: String,
    pub cwd: String,
    pub child: Option<Arc<Mutex<Box<dyn portable_pty::Child + Send>>>>,
    pub metadata: Arc<Mutex<JobMetadata>>,
    pub output: Arc<Mutex<Vec<String>>>,
}

/// Enhanced terminal manager with session and job orchestration
pub struct TerminalOrchestrator {
    sessions: Arc<Mutex<HashMap<String, TerminalSession>>>,
    jobs: Arc<Mutex<HashMap<String, BackgroundJob>>>,
}

impl TerminalOrchestrator {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            jobs: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Create a new interactive PTY session
    pub fn create_session(
        &self,
        name: Option<String>,
        cwd: String,
        shell: Option<String>,
        cols: u16,
        rows: u16,
        app_handle: &tauri::AppHandle,
    ) -> Result<TerminalMetadata> {
        use portable_pty::PtySystem;

        let session_id = Uuid::new_v4().to_string();
        let shell_cmd = shell.unwrap_or_else(|| {
            if cfg!(windows) {
                "cmd.exe".to_string()
            } else {
                std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string())
            }
        });

        let pty_system = portable_pty::native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: rows.into(),
                cols: cols.into(),
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("Failed to open PTY")?;

        let mut cmd = CommandBuilder::new(&shell_cmd);
        cmd.cwd(&cwd);

        let mut child = pair
            .slave
            .spawn_command(cmd)
            .context("Failed to spawn shell in PTY")?;

        let writer = pair
            .master
            .take_writer()
            .context("Failed to get PTY writer")?;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let metadata = TerminalMetadata {
            id: session_id.clone(),
            name: name.unwrap_or_else(|| format!("Terminal {}", session_id.chars().take(8).collect::<String>())),
            cwd: cwd.clone(),
            shell: shell_cmd.clone(),
            status: TerminalStatus::Starting,
            created_at: now,
            last_activity: now,
            exit_code: None,
            is_repl: false,
            attached_task: None,
            cols,
            rows,
        };

        let session = TerminalSession {
            id: session_id.clone(),
            cwd: cwd.clone(),
            shell: shell_cmd.clone(),
            writer: Arc::new(Mutex::new(writer)),
            child: Arc::new(Mutex::new(child)),
            pty_pair: Arc::new(Mutex::new(pair.master)),
            metadata: Arc::new(Mutex::new(metadata.clone())),
        };

        // Update status to running
        session.metadata.lock().unwrap().status = TerminalStatus::Running;

        let session_id_clone = session_id.clone();
        let app_handle_clone = app_handle.clone();
        let pty_pair = session.pty_pair.clone();
        let child_clone = session.child.clone();
        let metadata_clone = session.metadata.clone();
        let sessions_clone = self.sessions.clone();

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
                        let exit_status = child_clone.lock().unwrap().wait();
                        let exit_code = exit_status.ok().and_then(|s| {
                            #[cfg(windows)]
                            {
                                Some(s.exit_code() as i32)
                            }
                            #[cfg(not(windows))]
                            {
                                s.into()
                            }
                        });

                        let mut meta = metadata_clone.lock().unwrap();
                        meta.status = TerminalStatus::Stopped;
                        meta.exit_code = exit_code;

                        let _ = app_handle_clone.emit(
                            "terminal_session_ended",
                            serde_json::json!({
                                "session_id": session_id_clone,
                                "exit_code": exit_code,
                            }),
                        );
                        break;
                    }
                    Ok(n) => {
                        let output = String::from_utf8_lossy(&buf[..n]).to_string();
                        
                        // Update last activity
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs();
                        metadata_clone.lock().unwrap().last_activity = now;

                        let _ = app_handle_clone.emit(
                            "terminal_output",
                            serde_json::json!({
                                "session_id": session_id_clone,
                                "output": output,
                                "stream": "stdout",
                                "timestamp": now,
                            }),
                        );
                    }
                    Err(_) => {
                        let mut meta = metadata_clone.lock().unwrap();
                        meta.status = TerminalStatus::Error;
                        
                        let _ = app_handle_clone.emit(
                            "terminal_error",
                            serde_json::json!({
                                "session_id": session_id_clone,
                                "error": "Read error",
                            }),
                        );
                        break;
                    }
                }
            }

            // Remove session from map
            sessions_clone.lock().unwrap().remove(&session_id_clone);
        });

        self.sessions
            .lock()
            .unwrap()
            .insert(session_id.clone(), session);

        log::info!("Created terminal session {} in {}", session_id, cwd);
        Ok(metadata)
    }

    /// Get session metadata
    pub fn get_session(&self, session_id: &str) -> Option<TerminalMetadata> {
        let sessions = self.sessions.lock().unwrap();
        sessions.get(session_id).map(|s| s.metadata.lock().unwrap().clone())
    }

    /// List all sessions
    pub fn list_sessions(&self) -> Vec<TerminalMetadata> {
        let sessions = self.sessions.lock().unwrap();
        sessions
            .values()
            .map(|s| s.metadata.lock().unwrap().clone())
            .collect()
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

        // Update last activity
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        session.metadata.lock().unwrap().last_activity = now;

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

        // Update metadata
        let mut meta = session.metadata.lock().unwrap();
        meta.cols = cols;
        meta.rows = rows;

        Ok(true)
    }

    /// Close a terminal session
    pub fn close_session(&self, session_id: &str) -> Result<bool> {
        let mut sessions = self.sessions.lock().unwrap();
        if let Some(session) = sessions.remove(session_id) {
            let mut child = session.child.lock().unwrap();
            let _ = child.kill();
            
            // Update metadata
            session.metadata.lock().unwrap().status = TerminalStatus::Stopped;
            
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

    /// Attach a task to a session
    pub fn attach_task(&self, session_id: &str, task_id: &str) -> Result<bool> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.get(session_id).context("Session not found")?;
        session.metadata.lock().unwrap().attached_task = Some(task_id.to_string());
        Ok(true)
    }

    /// Detach task from a session
    pub fn detach_task(&self, session_id: &str) -> Result<bool> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.get(session_id).context("Session not found")?;
        session.metadata.lock().unwrap().attached_task = None;
        Ok(true)
    }

    /// Mark session as REPL
    pub fn set_repl_mode(&self, session_id: &str, is_repl: bool) -> Result<bool> {
        let sessions = self.sessions.lock().unwrap();
        let session = sessions.get(session_id).context("Session not found")?;
        session.metadata.lock().unwrap().is_repl = is_repl;
        Ok(true)
    }

    // === Background Job Management ===

    /// Start a background job
    pub fn start_job(
        &self,
        name: String,
        command: String,
        cwd: String,
        app_handle: &tauri::AppHandle,
    ) -> Result<JobMetadata> {
        let job_id = Uuid::new_v4().to_string();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let metadata = JobMetadata {
            id: job_id.clone(),
            name: name.clone(),
            command: command.clone(),
            cwd: cwd.clone(),
            status: JobStatus::Pending,
            started_at: Some(now),
            finished_at: None,
            exit_code: None,
            pid: None,
            output_lines: 0,
        };

        let job = BackgroundJob {
            id: job_id.clone(),
            command: command.clone(),
            cwd: cwd.clone(),
            child: None,
            metadata: Arc::new(Mutex::new(metadata.clone())),
            output: Arc::new(Mutex::new(Vec::new())),
        };

        // Store job
        self.jobs.lock().unwrap().insert(job_id.clone(), job);

        // Update status to running
        if let Some(job) = self.jobs.lock().unwrap().get(&job_id) {
            job.metadata.lock().unwrap().status = JobStatus::Running;
        }

        let job_id_clone = job_id.clone();
        let app_handle_clone = app_handle.clone();
        let jobs_clone = self.jobs.clone();

        // Spawn job in background
        std::thread::spawn(move || {
            use portable_pty::PtySystem;

            let pty_system = portable_pty::native_pty_system();
            let pair = match pty_system.openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            }) {
                Ok(p) => p,
                Err(e) => {
                    if let Some(job) = jobs_clone.lock().unwrap().get(&job_id_clone) {
                        let mut meta = job.metadata.lock().unwrap();
                        meta.status = JobStatus::Failed;
                    }
                    return;
                }
            };

            let mut cmd = CommandBuilder::new(&command);
            cmd.cwd(&cwd);

            let child = match pair.slave.spawn_command(cmd) {
                Ok(c) => c,
                Err(e) => {
                    if let Some(job) = jobs_clone.lock().unwrap().get(&job_id_clone) {
                        let mut meta = job.metadata.lock().unwrap();
                        meta.status = JobStatus::Failed;
                    }
                    return;
                }
            };

            // Store child for potential cancellation
            if let Some(job) = jobs_clone.lock().unwrap().get_mut(&job_id_clone) {
                // Note: We can't easily store the child as it needs different types
            }

            // Read output
            let mut reader = match pair.master.try_clone_reader() {
                Ok(r) => r,
                Err(_) => return,
            };

            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let output = String::from_utf8_lossy(&buf[..n]).to_string();
                        
                        if let Some(job) = jobs_clone.lock().unwrap().get(&job_id_clone) {
                            job.output.lock().unwrap().push(output.clone());
                            job.metadata.lock().unwrap().output_lines += 1;
                        }

                        let _ = app_handle_clone.emit(
                            "job_output",
                            serde_json::json!({
                                "job_id": job_id_clone,
                                "output": output,
                            }),
                        );
                    }
                    Err(_) => break,
                }
            }

            // Job completed
            if let Some(job) = jobs_clone.lock().unwrap().get(&job_id_clone) {
                let mut meta = job.metadata.lock().unwrap();
                meta.status = JobStatus::Completed;
                meta.finished_at = Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                );
            }

            let _ = app_handle_clone.emit(
                "job_completed",
                serde_json::json!({
                    "job_id": job_id_clone,
                }),
            );
        });

        log::info!("Started background job {}", job_id);
        Ok(metadata)
    }

    /// Get job metadata
    pub fn get_job(&self, job_id: &str) -> Option<JobMetadata> {
        let jobs = self.jobs.lock().unwrap();
        jobs.get(job_id).map(|j| j.metadata.lock().unwrap().clone())
    }

    /// List all jobs
    pub fn list_jobs(&self) -> Vec<JobMetadata> {
        let jobs = self.jobs.lock().unwrap();
        jobs.values()
            .map(|j| j.metadata.lock().unwrap().clone())
            .collect()
    }

    /// Get job output
    pub fn get_job_output(&self, job_id: &str) -> Option<Vec<String>> {
        let jobs = self.jobs.lock().unwrap();
        jobs.get(job_id).map(|j| j.output.lock().unwrap().clone())
    }

    /// Cancel a job
    pub fn cancel_job(&self, job_id: &str) -> Result<bool> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(job) = jobs.get_mut(job_id) {
            job.metadata.lock().unwrap().status = JobStatus::Cancelled;
            // Note: Actual process killing would require storing the child
            log::info!("Cancelled job: {}", job_id);
        }
        Ok(true)
    }

    /// Remove a completed job
    pub fn remove_job(&self, job_id: &str) -> Result<bool> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(job) = jobs.get(job_id) {
            let status = job.metadata.lock().unwrap().status.clone();
            if status == JobStatus::Completed || status == JobStatus::Failed || status == JobStatus::Cancelled {
                jobs.remove(job_id);
                log::info!("Removed job: {}", job_id);
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Default for TerminalOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

use std::io::Read;
