use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, RwLock};
use tauri::Emitter;

/// Supported preview targets
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PreviewTarget {
    Web,
    Ios,
    Android,
}

impl PreviewTarget {
    pub fn command_args(&self, port: u16) -> Vec<String> {
        match self {
            PreviewTarget::Web => vec![
                "expo".to_string(), "start".to_string(),
                "--port".to_string(), port.to_string(),
                "--web".to_string(), "--host".to_string(), "localhost".to_string(),
            ],
            PreviewTarget::Ios => vec![
                "expo".to_string(), "start".to_string(),
                "--port".to_string(), port.to_string(),
                "--ios".to_string(),
            ],
            PreviewTarget::Android => vec![
                "expo".to_string(), "start".to_string(),
                "--port".to_string(), port.to_string(),
                "--android".to_string(),
            ],
        }
    }

    pub fn default_port(&self) -> u16 {
        match self {
            PreviewTarget::Web => 19000,
            PreviewTarget::Ios => 19000,
            PreviewTarget::Android => 19000,
        }
    }
}

/// Preview session status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PreviewStatus {
    Idle,
    Starting { message: String },
    Building { progress: Option<u8> },
    Ready { url: String, port: u16 },
    Error { message: String, recoverable: bool },
    Stopped,
}

impl Default for PreviewStatus {
    fn default() -> Self {
        Self::Idle
    }
}

impl PreviewStatus {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Starting { .. } | Self::Building { .. } | Self::Ready { .. })
    }
}

/// Device information for mobile preview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub device_type: DeviceType,
    pub platform: PreviewTarget,
    pub is_connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceType {
    Simulator,
    Emulator,
    PhysicalDevice,
}

/// Health check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub session_id: String,
    pub is_healthy: bool,
    pub response_time_ms: Option<u64>,
    pub error: Option<String>,
    pub checked_at: String,
}

/// Log entry from preview process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewLogEntry {
    pub timestamp: String,
    pub stream: LogStream,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogStream {
    Stdout,
    Stderr,
}

/// Preview session metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewSession {
    pub id: String,
    pub target: PreviewTarget,
    pub port: u16,
    pub project_root: PathBuf,
    pub status: PreviewStatus,
    pub url: Option<String>,
    pub created_at: String,
    pub last_activity: String,
}

/// Runtime state for a preview session
pub struct PreviewSessionRuntime {
    pub session: PreviewSession,
    pub process: Arc<Mutex<Option<Child>>>,
    pub log_buffer: Arc<Mutex<Vec<PreviewLogEntry>>>,
    pub last_health_check: Arc<Mutex<Option<HealthCheck>>>,
    app_handle: tauri::AppHandle,
}

impl PreviewSessionRuntime {
    pub fn new(
        target: PreviewTarget,
        port: u16,
        project_root: PathBuf,
        app_handle: tauri::AppHandle,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            session: PreviewSession {
                id: uuid::Uuid::new_v4().to_string(),
                target,
                port,
                project_root,
                status: PreviewStatus::Idle,
                url: None,
                created_at: now.clone(),
                last_activity: now,
            },
            process: Arc::new(Mutex::new(None)),
            log_buffer: Arc::new(Mutex::new(Vec::new())),
            last_health_check: Arc::new(Mutex::new(None)),
            app_handle,
        }
    }

    pub async fn start(&mut self) -> Result<(), String> {
        if !self.session.project_root.exists() {
            return Err(format!(
                "Project root does not exist: {}",
                self.session.project_root.display()
            ));
        }

        self.update_status(PreviewStatus::Starting {
            message: format!("Starting {:?} preview...", self.session.target),
        });

        let port = self.session.port;
        let args = self.session.target.command_args(port);

        let mut cmd = Command::new("npx");
        cmd.args(&args)
            .current_dir(&self.session.project_root)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .env("EXPO_NO_TELEMETRY", "1")
            .env("CI", "1");

        let mut child = cmd.spawn().map_err(|e| {
            self.update_status(PreviewStatus::Error {
                message: format!("Failed to spawn preview process: {}", e),
                recoverable: true,
            });
            format!("Failed to spawn preview process: {}", e)
        })?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let session_id = self.session.id.clone();
        let process_ref = self.process.clone();
        let log_buffer = self.log_buffer.clone();
        let app_handle = self.app_handle.clone();
        let target = self.session.target.clone();

        {
            let mut proc_guard = process_ref.lock().await;
            *proc_guard = Some(child);
        }

        // Process exit monitor
        {
            let proc_clone = process_ref.clone();
            let app_clone = app_handle.clone();
            let sid_clone = session_id.clone();
            tokio::spawn(async move {
                loop {
                    let exit_status = {
                        let mut guard = proc_clone.lock().await;
                        if let Some(mut child) = guard.take() {
                            match child.wait().await {
                                Ok(status) => {
                                    let code = status.code().unwrap_or(-1);
                                    Some(format!("exited with code {}", code))
                                }
                                Err(e) => Some(format!("wait failed: {}", e)),
                            }
                        } else {
                            break;
                        }
                    };
                    if let Some(reason) = exit_status {
                        let _ = app_clone.emit("preview_process_ended", serde_json::json!({
                            "session_id": sid_clone,
                            "reason": reason
                        }));
                    }
                    break;
                }
            });
        }

        // Stdout reader
        if let Some(stdout) = stdout {
            let reader = BufReader::new(stdout);
            let app_clone = app_handle.clone();
            let sid_clone = session_id.clone();
            let log_buf_clone = log_buffer.clone();
            let proc_clone = process_ref.clone();

            tokio::spawn(async move {
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let log = PreviewLogEntry {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        stream: LogStream::Stdout,
                        content: line.clone(),
                    };
                    {
                        let mut buf = log_buf_clone.lock().await;
                        buf.push(log.clone());
                        if buf.len() > 500 {
                            buf.drain(..100);
                        }
                    }
                    let _ = app_clone.emit("preview_log", serde_json::json!({
                        "session_id": sid_clone,
                        "log": log
                    }));

                    // Check for URL and state transitions
                    if let Some(url) = extract_url(&line) {
                        let _ = app_clone.emit("preview_ready", serde_json::json!({
                            "session_id": sid_clone,
                            "url": url,
                            "port": port,
                            "target": target
                        }));
                    }
                }
            });
        }

        // Stderr reader
        if let Some(stderr) = stderr {
            let reader = BufReader::new(stderr);
            let app_clone = app_handle.clone();
            let sid_clone = session_id.clone();
            let log_buf_clone = log_buffer.clone();

            tokio::spawn(async move {
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let log = PreviewLogEntry {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        stream: LogStream::Stderr,
                        content: line.clone(),
                    };
                    {
                        let mut buf = log_buf_clone.lock().await;
                        buf.push(log.clone());
                        if buf.len() > 500 {
                            buf.drain(..100);
                        }
                    }
                    let _ = app_clone.emit("preview_log", serde_json::json!({
                        "session_id": sid_clone,
                        "log": log
                    }));

                    // Check for errors
                    if line.contains("error:") || line.contains("Error:") || line.contains("FATAL") {
                        let _ = app_clone.emit("preview_error", serde_json::json!({
                            "session_id": sid_clone,
                            "message": line
                        }));
                    }
                }
            });
        }

        self.update_last_activity();
        Ok(())
    }

    pub async fn stop(&mut self) -> Result<(), String> {
        {
            let mut proc_guard = self.process.lock().await;
            if let Some(mut child) = proc_guard.take() {
                let _ = child.kill().await;
                let _ = child.wait().await;
            }
        }
        self.update_status(PreviewStatus::Stopped);
        let _ = self.app_handle.emit("preview_stopped", serde_json::json!({
            "session_id": self.session.id
        }));
        Ok(())
    }

    pub async fn restart(&mut self) -> Result<(), String> {
        self.stop().await?;
        tokio::time::sleep(Duration::from_secs(1)).await;

        // Wait for port to be available
        let port = self.session.port;
        if TcpListener::bind(("127.0.0.1", port)).is_err() {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }

        self.start().await
    }

    pub async fn health_check(&self) -> HealthCheck {
        let start = Instant::now();
        let session_id = self.session.id.clone();

        // Try to connect to the preview URL
        let (is_healthy, error) = if let Some(ref url) = self.session.url {
            match reqwest::Client::new()
                .get(url)
                .timeout(Duration::from_secs(5))
                .send()
                .await
            {
                Ok(resp) => (resp.status().is_success(), None),
                Err(e) => (false, Some(e.to_string())),
            }
        } else {
            (false, Some("No preview URL available".to_string()))
        };

        let health = HealthCheck {
            session_id,
            is_healthy,
            response_time_ms: Some(start.elapsed().as_millis() as u64),
            error,
            checked_at: chrono::Utc::now().to_rfc3339(),
        };

        {
            let mut last = self.last_health_check.lock().await;
            *last = Some(health.clone());
        }

        health
    }

    pub async fn get_logs(&self, limit: Option<usize>) -> Vec<PreviewLogEntry> {
        let buf = self.log_buffer.lock().await;
        match limit {
            Some(n) => buf.iter().rev().take(n).cloned().collect::<Vec<_>>().into_iter().rev().collect(),
            None => buf.clone(),
        }
    }

    pub async fn is_process_running(&self) -> bool {
        let mut guard = self.process.lock().await;
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => true,
                _ => false,
            }
        } else {
            false
        }
    }

    fn update_status(&mut self, status: PreviewStatus) {
        self.session.status = status;
        self.update_last_activity();
    }

    fn update_last_activity(&mut self) {
        self.session.last_activity = chrono::Utc::now().to_rfc3339();
    }
}

/// Extract URL from output line
fn extract_url(line: &str) -> Option<String> {
    let patterns = ["http://localhost:", "http://127.0.0.1:"];
    for pattern in &patterns {
        if let Some(pos) = line.find(pattern) {
            let rest = &line[pos..];
            let end = rest
                .find(|c: char| c.is_whitespace() || c == '"' || c == '<' || c == '>')
                .unwrap_or(rest.len());
            let url = &rest[..end];
            if url.starts_with("http://") {
                return Some(url.to_string());
            }
        }
    }
    None
}

/// Preview orchestrator managing multiple sessions
pub struct PreviewOrchestrator {
    sessions: Arc<RwLock<HashMap<String, Arc<Mutex<PreviewSessionRuntime>>>>>,
    devices: Arc<RwLock<Vec<DeviceInfo>>>,
    app_handle: Option<tauri::AppHandle>,
}

impl PreviewOrchestrator {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            devices: Arc::new(RwLock::new(Vec::new())),
            app_handle: None,
        }
    }

    pub fn with_app_handle(mut self, app_handle: tauri::AppHandle) -> Self {
        self.app_handle = Some(app_handle);
        self
    }

    pub async fn create_session(
        &self,
        target: PreviewTarget,
        port: Option<u16>,
        project_root: PathBuf,
    ) -> Result<String, String> {
        let app_handle = self.app_handle.clone().ok_or("App handle not set")?;
        let port = port.unwrap_or_else(|| self.find_available_port(target.default_port()));

        let runtime = PreviewSessionRuntime::new(target, port, project_root, app_handle);
        let session_id = runtime.session.id.clone();
        let runtime = Arc::new(Mutex::new(runtime));

        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id.clone(), runtime);
        }

        Ok(session_id)
    }

    pub async fn start_session(&self, session_id: &str) -> Result<(), String> {
        let sessions = self.sessions.read().await;
        let runtime = sessions.get(session_id).ok_or("Session not found")?;
        let mut runtime = runtime.lock().await;
        runtime.start().await
    }

    pub async fn stop_session(&self, session_id: &str) -> Result<(), String> {
        let sessions = self.sessions.read().await;
        let runtime = sessions.get(session_id).ok_or("Session not found")?;
        let mut runtime = runtime.lock().await;
        runtime.stop().await
    }

    pub async fn restart_session(&self, session_id: &str) -> Result<(), String> {
        let sessions = self.sessions.read().await;
        let runtime = sessions.get(session_id).ok_or("Session not found")?;
        let mut runtime = runtime.lock().await;
        runtime.restart().await
    }

    pub async fn remove_session(&self, session_id: &str) -> Result<(), String> {
        // Stop first if running
        let _ = self.stop_session(session_id).await;

        let mut sessions = self.sessions.write().await;
        sessions.remove(session_id);
        Ok(())
    }

    pub async fn get_session(&self, session_id: &str) -> Option<PreviewSession> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).map(|r| {
            let runtime = r.blocking_lock();
            runtime.session.clone()
        })
    }

    pub async fn list_sessions(&self) -> Vec<PreviewSession> {
        let sessions = self.sessions.read().await;
        sessions
            .values()
            .map(|r| {
                let runtime = r.blocking_lock();
                runtime.session.clone()
            })
            .collect()
    }

    pub async fn get_session_logs(
        &self,
        session_id: &str,
        limit: Option<usize>,
    ) -> Result<Vec<PreviewLogEntry>, String> {
        let sessions = self.sessions.read().await;
        let runtime = sessions.get(session_id).ok_or("Session not found")?;
        let runtime = runtime.lock().await;
        Ok(runtime.get_logs(limit).await)
    }

    pub async fn check_session_health(&self, session_id: &str) -> Result<HealthCheck, String> {
        let sessions = self.sessions.read().await;
        let runtime = sessions.get(session_id).ok_or("Session not found")?;
        let runtime = runtime.lock().await;
        Ok(runtime.health_check().await)
    }

    pub async fn refresh_devices(&self) -> Result<Vec<DeviceInfo>, String> {
        // Query connected devices via Expo CLI or platform tools
        let mut devices = Vec::new();

        // Check for iOS simulators
        if let Ok(output) = std::process::Command::new("xcrun")
            .args(["simctl", "list", "devices", "--json"])
            .output()
        {
            if output.status.success() {
                if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&output.stdout) {
                    if let Some(devices_obj) = json.get("devices").and_then(|d| d.as_object()) {
                        for (runtime, device_list) in devices_obj {
                            if runtime.contains("iOS") {
                                if let Some(list) = device_list.as_array() {
                                    for device in list {
                                        if let (Some(name), Some(id), Some(is_available)) = (
                                            device.get("name").and_then(|n| n.as_str()),
                                            device.get("udid").and_then(|u| u.as_str()),
                                            device.get("isAvailable").and_then(|a| a.as_bool()),
                                        ) {
                                            devices.push(DeviceInfo {
                                                id: id.to_string(),
                                                name: name.to_string(),
                                                device_type: DeviceType::Simulator,
                                                platform: PreviewTarget::Ios,
                                                is_connected: is_available,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Check for Android emulators/devices
        if let Ok(output) = std::process::Command::new("adb").args(["devices", "-l"]).output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines().skip(1) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        let id = parts[0];
                        let is_device = parts[1] == "device";
                        let name = parts.iter()
                            .find(|p| p.starts_with("model:"))
                            .map(|p| p.trim_start_matches("model:"))
                            .unwrap_or(id);

                        devices.push(DeviceInfo {
                            id: id.to_string(),
                            name: name.to_string(),
                            device_type: DeviceType::Emulator,
                            platform: PreviewTarget::Android,
                            is_connected: is_device,
                        });
                    }
                }
            }
        }

        // Update stored devices
        {
            let mut stored = self.devices.write().await;
            *stored = devices.clone();
        }

        Ok(devices)
    }

    pub async fn get_devices(&self) -> Vec<DeviceInfo> {
        let devices = self.devices.read().await;
        devices.clone()
    }

    fn find_available_port(&self, start_port: u16) -> u16 {
        for port in start_port..=19999 {
            if TcpListener::bind(("127.0.0.1", port)).is_ok() {
                return port;
            }
        }
        start_port
    }
}

impl Default for PreviewOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preview_target_command_args() {
        let web = PreviewTarget::Web;
        let args = web.command_args(19000);
        assert!(args.contains(&"--web".to_string()));

        let ios = PreviewTarget::Ios;
        let args = ios.command_args(19001);
        assert!(args.contains(&"--ios".to_string()));

        let android = PreviewTarget::Android;
        let args = android.command_args(19002);
        assert!(args.contains(&"--android".to_string()));
    }

    #[test]
    fn test_preview_status_is_running() {
        assert!(!PreviewStatus::Idle.is_running());
        assert!(PreviewStatus::Starting { message: "".into() }.is_running());
        assert!(PreviewStatus::Building { progress: None }.is_running());
        assert!(PreviewStatus::Ready { url: "".into(), port: 0 }.is_running());
        assert!(!PreviewStatus::Error { message: "".into(), recoverable: false }.is_running());
        assert!(!PreviewStatus::Stopped.is_running());
    }

    #[test]
    fn test_extract_url() {
        assert_eq!(
            extract_url("Metro waiting on http://localhost:19000"),
            Some("http://localhost:19000".to_string())
        );
        assert_eq!(
            extract_url("Ready at http://127.0.0.1:8081"),
            Some("http://127.0.0.1:8081".to_string())
        );
        assert_eq!(extract_url("Building..."), None);
    }

    #[test]
    fn test_preview_orchestrator_new() {
        let orchestrator = PreviewOrchestrator::new();
        assert!(orchestrator.app_handle.is_none());
    }

    #[test]
    fn test_device_info_serialization() {
        let device = DeviceInfo {
            id: "test-123".to_string(),
            name: "iPhone 15".to_string(),
            device_type: DeviceType::Simulator,
            platform: PreviewTarget::Ios,
            is_connected: true,
        };
        let json = serde_json::to_string(&device).unwrap();
        assert!(json.contains("test-123"));
        assert!(json.contains("iPhone 15"));
        assert!(json.contains("simulator"));
    }

    #[test]
    fn test_health_check_serialization() {
        let health = HealthCheck {
            session_id: "session-1".to_string(),
            is_healthy: true,
            response_time_ms: Some(42),
            error: None,
            checked_at: "2026-04-07T00:00:00Z".to_string(),
        };
        let json = serde_json::to_string(&health).unwrap();
        assert!(json.contains("session-1"));
        assert!(json.contains("42"));
    }

    #[tokio::test]
    async fn test_preview_orchestrator_list_sessions_empty() {
        let orchestrator = PreviewOrchestrator::new();
        let sessions = orchestrator.list_sessions().await;
        assert!(sessions.is_empty());
    }

    #[tokio::test]
    async fn test_preview_orchestrator_refresh_devices() {
        let orchestrator = PreviewOrchestrator::new();
        // This will fail if adb/xcrun are not installed, but should not panic
        let result = orchestrator.refresh_devices().await;
        // We just verify it returns without error (devices may be empty)
        assert!(result.is_ok());
    }
}
