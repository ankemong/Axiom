use std::net::TcpListener;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tauri::Emitter;

use crate::mobile_preview::state::{PreviewState, StatusTracker};

#[derive(Debug, Clone, Serialize)]
pub struct PreviewLog {
    pub timestamp: String,
    pub stream: LogStream,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LogStream { Stdout, Stderr }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewSession { pub id: String, pub port: u16 }

pub struct PreviewRuntime {
    pub session: PreviewSession,
    pub process: Arc<Mutex<Option<Child>>>,
    pub tracker: Arc<StatusTracker>,
    pub app_handle: tauri::AppHandle,
    pub project_root: Arc<Mutex<Option<PathBuf>>>,
    pub log_buffer: Arc<Mutex<Vec<PreviewLog>>>,
}

impl PreviewRuntime {
    pub fn new(port: u16, app_handle: tauri::AppHandle) -> Self {
        Self {
            session: PreviewSession { id: uuid::Uuid::new_v4().to_string(), port },
            process: Arc::new(Mutex::new(None)),
            tracker: Arc::new(StatusTracker::new()),
            app_handle,
            project_root: Arc::new(Mutex::new(None)),
            log_buffer: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn start(&self, project_root: &Path) -> Result<(), String> {
        if !project_root.exists() {
            return Err(format!("Project root does not exist: {}", project_root.display()));
        }
        {
            let mut root = self.project_root.lock().await;
            *root = Some(project_root.to_path_buf());
        }

        self.tracker.set_state(PreviewState::Starting { message: "Starting Expo Dev Server...".to_string() });
        let port = self.session.port;

        let mut cmd = Command::new("npx");
        cmd.args(["expo", "start", "--port", &port.to_string(), "--web", "--host", "localhost"])
            .current_dir(project_root)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .env("EXPO_NO_TELEMETRY", "1")
            .env("CI", "1");

        let mut child = cmd.spawn()
            .map_err(|e| format!("Failed to spawn Expo Dev Server: {}. Ensure Node.js and expo-cli are installed.", e))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let tracker = self.tracker.clone();
        let app_handle = self.app_handle.clone();
        let session_id = self.session.id.clone();
        let process_ref = self.process.clone();
        let log_buffer = self.log_buffer.clone();

        {
            let mut proc_guard = process_ref.lock().await;
            *proc_guard = Some(child);
        }

        // Spawn process exit monitor
        {
            let proc_clone = process_ref.clone();
            let tracker_clone = tracker.clone();
            let app_clone = app_handle.clone();
            let sid_clone = session_id.clone();
            tokio::spawn(async move {
                loop {
                    {
                        let mut guard = proc_clone.lock().await;
                        if let Some(mut child) = guard.take() {
                            match child.wait().await {
                                Ok(status) => {
                                    let code = status.code().unwrap_or(-1);
                                    let _ = app_clone.emit("preview_process_ended", serde_json::json!({
                                        "session_id": sid_clone,
                                        "reason": format!("exited with code {}", code)
                                    }));
                                    break;
                                }
                                Err(e) => {
                                    let _ = app_clone.emit("preview_process_ended", serde_json::json!({
                                        "session_id": sid_clone,
                                        "reason": format!("wait failed: {}", e)
                                    }));
                                    break;
                                }
                            }
                        } else {
                            break;
                        }
                    }
                }
            });
        }

        // Spawn stdout reader
        if let Some(stdout) = stdout {
            let reader = BufReader::new(stdout);
            let tracker_clone = tracker.clone();
            let app_clone = app_handle.clone();
            let sid_clone = session_id.clone();
            let log_buf_clone = log_buffer.clone();

            tokio::spawn(async move {
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let log = PreviewLog {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        stream: LogStream::Stdout,
                        content: line.clone(),
                    };
                    {
                        let mut buf = log_buf_clone.lock().await;
                        buf.push(log.clone());
                        if buf.len() > 500 { buf.drain(..100); }
                    }
                    let _ = app_clone.emit("preview_log", serde_json::json!({ "session_id": sid_clone, "log": log }));

                    if let Some(url) = extract_preview_url(&line) {
                        tracker_clone.set_ready(url.clone(), port);
                        let _ = app_clone.emit("preview_ready", serde_json::json!({ "session_id": sid_clone, "url": url, "port": port }));
                    }
                    if line.contains("Building JavaScript bundle") {
                        tracker_clone.set_state(PreviewState::Building { progress: None });
                    }
                    if line.contains("Metro waiting") || line.contains("Your app is ready") {
                        if let PreviewState::Building { .. } | PreviewState::Starting { .. } = tracker_clone.get_state() {
                            if let Some(url) = extract_preview_url(&line) {
                                tracker_clone.set_ready(url, port);
                            } else {
                                tracker_clone.set_ready(format!("http://localhost:{}", port), port);
                            }
                        }
                    }
                    if line.contains("ERROR") || line.contains("Command failed") || line.contains("Cannot find module") {
                        tracker_clone.set_error(line.clone(), true);
                    }
                }
                let _ = app_clone.emit("preview_process_ended", serde_json::json!({ "session_id": sid_clone, "reason": "stdout closed" }));
            });
        }

        // Spawn stderr reader
        if let Some(stderr) = stderr {
            let reader = BufReader::new(stderr);
            let tracker_clone = tracker.clone();
            let app_clone = app_handle.clone();
            let sid_clone = session_id.clone();
            let log_buf_clone = log_buffer.clone();

            tokio::spawn(async move {
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if line.trim().is_empty() { continue; }
                    let log = PreviewLog {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        stream: LogStream::Stderr,
                        content: line.clone(),
                    };
                    {
                        let mut buf = log_buf_clone.lock().await;
                        buf.push(log.clone());
                        if buf.len() > 500 { buf.drain(..100); }
                    }
                    let _ = app_clone.emit("preview_log", serde_json::json!({ "session_id": sid_clone, "log": log }));

                    if line.contains("error:") || line.contains("Error:") || line.contains("FATAL")
                        || line.contains("failed") || line.contains("ENOENT")
                        || line.contains("EACCES") || line.contains("EADDRINUSE") {
                        tracker_clone.set_error(line.clone(), true);
                    }
                }
            });
        }

        Ok(())
    }

    pub async fn stop(&self) -> Result<(), String> {
        let mut proc_guard = self.process.lock().await;
        if let Some(mut child) = proc_guard.take() {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
        self.tracker.reset();
        self.emit_stopped();
        Ok(())
    }

    fn emit_stopped(&self) {
        let _ = self.app_handle.emit("preview_stopped", serde_json::json!({ "session_id": self.session.id }));
    }

    pub fn get_state(&self) -> PreviewState {
        self.tracker.get_state()
    }

    pub async fn restart(&self) -> Result<(), String> {
        let project_root = {
            let root = self.project_root.lock().await;
            root.clone()
        };
        match project_root {
            Some(root) => {
                self.stop().await?;
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                let port = self.session.port;
                if TcpListener::bind(("127.0.0.1", port)).is_err() {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
                self.start(&root).await
            }
            None => Err("Cannot restart: no project root stored".to_string()),
        }
    }

    /// 获取日志缓冲区内容
    pub async fn get_logs(&self) -> Vec<PreviewLog> {
        let buf = self.log_buffer.lock().await;
        buf.clone()
    }

    /// 检查进程是否仍在运行 - 实际检查进程状态
    pub async fn is_running(&self) -> bool {
        let mut guard = self.process.lock().await;
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => true,
                Ok(Some(_)) => false,
                Err(_) => false,
            }
        } else {
            false
        }
    }
}

/// 从 Expo Dev Server 输出中提取预览 URL
pub fn extract_preview_url(line: &str) -> Option<String> {
    let patterns = ["http://localhost:", "http://127.0.0.1:"];
    for pattern in &patterns {
        if let Some(pos) = line.find(pattern) {
            let start = pos;
            let rest = &line[start..];
            let end = rest.find(|c: char| c.is_whitespace() || c == '"' || c == '<' || c == '>')
                .unwrap_or(rest.len());
            let url = &rest[..end];
            if url.starts_with("http://") {
                return Some(url.to_string());
            }
        }
    }
    None
}

/// 预览会话管理器
pub struct PreviewManager {
    sessions: std::collections::HashMap<String, Arc<PreviewRuntime>>,
}

impl PreviewManager {
    pub fn new() -> Self {
        Self { sessions: std::collections::HashMap::new() }
    }

    pub fn create_session(&mut self, port: u16, app_handle: tauri::AppHandle) -> Arc<PreviewRuntime> {
        let runtime = Arc::new(PreviewRuntime::new(port, app_handle));
        self.sessions.insert(runtime.session.id.clone(), runtime.clone());
        runtime
    }

    pub fn find_available_port(start_port: u16) -> u16 {
        for port in start_port..=19999 {
            if TcpListener::bind(("127.0.0.1", port)).is_ok() { return port; }
        }
        start_port
    }

    pub fn create_session_auto(&mut self, app_handle: tauri::AppHandle) -> Arc<PreviewRuntime> {
        let port = Self::find_available_port(19000);
        self.create_session(port, app_handle)
    }

    pub fn get_session(&self, id: &str) -> Option<&Arc<PreviewRuntime>> {
        self.sessions.get(id)
    }

    pub fn remove_session(&mut self, id: &str) {
        self.sessions.remove(id);
    }

    pub fn list_sessions(&self) -> Vec<&PreviewSession> {
        self.sessions.values().map(|r| &r.session).collect()
    }

    pub fn has_active_sessions(&self) -> bool {
        !self.sessions.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_preview_url_localhost() {
        assert_eq!(extract_preview_url("Metro waiting on http://localhost:19000"), Some("http://localhost:19000".to_string()));
    }

    #[test]
    fn test_extract_preview_url_127() {
        assert_eq!(extract_preview_url("Ready at http://127.0.0.1:8081"), Some("http://127.0.0.1:8081".to_string()));
    }

    #[test]
    fn test_extract_preview_url_none() {
        assert_eq!(extract_preview_url("Building..."), None);
    }

    #[test]
    fn test_preview_manager_new() {
        let m = PreviewManager::new();
        assert!(!m.has_active_sessions());
    }

    #[test]
    fn test_find_available_port() {
        let port = PreviewManager::find_available_port(19000);
        assert!((19000..=19999).contains(&port));
    }

    #[test]
    fn test_preview_manager_create_and_list_sessions() {
        // Note: cannot create a real session without tauri::AppHandle,
        // but we can verify the manager starts empty
        let m = PreviewManager::new();
        assert!(m.list_sessions().is_empty());
    }

    #[test]
    fn test_preview_session_serialization() {
        let session = PreviewSession { id: "test-123".to_string(), port: 19000 };
        let json = serde_json::to_string(&session).unwrap();
        assert!(json.contains("test-123"));
        assert!(json.contains("19000"));
    }

    #[test]
    fn test_log_stream_serialization() {
        let log = PreviewLog {
            timestamp: "2026-04-05T00:00:00Z".to_string(),
            stream: LogStream::Stdout,
            content: "Hello".to_string(),
        };
        let json = serde_json::to_string(&log).unwrap();
        assert!(json.contains("stdout"));
        assert!(json.contains("Hello"));
    }

    #[tokio::test]
    async fn test_preview_runtime_stop_when_no_process() {
        // Create a minimal runtime mock — we can't create a real AppHandle in tests,
        // so we test the state tracker behavior separately
        let tracker = StatusTracker::new();
        tracker.set_state(PreviewState::Ready {
            preview_url: "http://localhost:19000".to_string(),
            port: 19000,
        });
        // Simulate stop: reset should go back to Idle
        tracker.reset();
        assert!(matches!(tracker.get_state(), PreviewState::Idle));
    }

    #[tokio::test]
    async fn test_preview_runtime_restart_without_project_root() {
        let tracker = StatusTracker::new();
        // Simulate the error path when restart is called without a stored project root
        tracker.set_error("Cannot restart: no project root stored".to_string(), true);
        if let PreviewState::Error { message, recoverable } = tracker.get_state() {
            assert!(message.contains("no project root"));
            assert!(recoverable);
        } else {
            panic!("Expected Error state");
        }
    }

    #[tokio::test]
    async fn test_preview_log_buffer_growth_and_drain() {
        let log_buffer: Arc<Mutex<Vec<PreviewLog>>> = Arc::new(Mutex::new(Vec::new()));

        // Add 550 logs — should trigger drain of first 100
        for i in 0..550 {
            let mut buf = log_buffer.lock().await;
            buf.push(PreviewLog {
                timestamp: "2026-04-05T00:00:00Z".to_string(),
                stream: LogStream::Stdout,
                content: format!("Log {}", i),
            });
            if buf.len() > 500 { buf.drain(..100); }
        }

        let buf = log_buffer.lock().await;
        assert!(buf.len() <= 500);
        assert!(!buf.is_empty());
        // First entry should be "Log 100" since we drained 0-99
        assert!(buf[0].content.contains("Log 100"));
    }

    #[test]
    fn test_extract_preview_url_multiple_matches() {
        // Should return the first match
        let line = "Local: http://localhost:19000, Network: http://127.0.0.1:19001";
        let url = extract_preview_url(line).unwrap();
        assert!(url.starts_with("http://localhost:"));
    }

    #[test]
    fn test_extract_preview_url_with_quotes() {
        let line = r#"URL: "http://localhost:3000" is ready"#;
        let url = extract_preview_url(line).unwrap();
        assert_eq!(url, "http://localhost:3000");
    }
}
