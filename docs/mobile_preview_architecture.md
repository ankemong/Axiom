# Mobile Preview Architecture - Axiom

本文档定义 Axiom 移动预览功能的技术架构，包括项目检测、预览运行时、QR 码生成和安全约束。

---

## 1. 项目检测机制

### 1.1 检测流程

```
工作区根目录
  → 查找 app.json / app.config.js / app.config.ts
  → 查找 package.json
  → 检查 dependencies 中是否有 expo / react-native
  → 读取 Expo SDK 版本
  → 验证 Metro bundler 配置
  → 返回项目状态
```

### 1.2 项目状态枚举

```typescript
type ProjectStatus =
  | { type: 'expo_ready'; sdkVersion: string; metroConfig: boolean }
  | { type: 'expo_missing_deps'; missing: string[] }
  | { type: 'expo_unsupported_sdk'; version: string; minSupported: string }
  | { type: 'no_mobile_project' }
  | { type: 'error'; message: string }
```

### 1.3 Rust 实现

```rust
// src-tauri/src/mobile_preview/detector.rs

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProjectStatus {
    ExpoReady {
        sdk_version: String,
        metro_config: bool,
        project_root: String,
    },
    ExpoMissingDeps {
        missing: Vec<String>,
    },
    ExpoUnsupportedSdk {
        version: String,
        min_supported: String,
    },
    NoMobileProject,
    Error {
        message: String,
    },
}

/// Detect mobile project in a workspace directory
pub fn detect_project(workspace_path: &Path) -> ProjectStatus {
    // Check for app.json / app.config.js
    let has_app_json = workspace_path.join("app.json").exists()
        || workspace_path.join("app.config.js").exists()
        || workspace_path.join("app.config.ts").exists();

    if !has_app_json {
        return ProjectStatus::NoMobileProject;
    }

    // Check package.json for expo dependency
    let package_json_path = workspace_path.join("package.json");
    if !package_json_path.exists() {
        return ProjectStatus::NoMobileProject;
    }

    let package_content = match std::fs::read_to_string(&package_json_path) {
        Ok(c) => c,
        Err(e) => return ProjectStatus::Error { message: e.to_string() },
    };

    let package: serde_json::Value = match serde_json::from_str(&package_content) {
        Ok(v) => v,
        Err(e) => return ProjectStatus::Error { message: format!("Invalid package.json: {}", e) },
    };

    let deps = package.get("dependencies").and_then(|d| d.as_object());
    let dev_deps = package.get("devDependencies").and_then(|d| d.as_object());

    let has_expo = deps.map(|d| d.contains_key("expo")).unwrap_or(false)
        || dev_deps.map(|d| d.contains_key("expo")).unwrap_or(false);

    if !has_expo {
        return ProjectStatus::ExpoMissingDeps {
            missing: vec!["expo".to_string()],
        };
    }

    // Read SDK version from app.json
    let app_json_path = workspace_path.join("app.json");
    if app_json_path.exists() {
        let app_content = std::fs::read_to_string(&app_json_path).unwrap_or_default();
        let app_json: serde_json::Value = serde_json::from_str(&app_content).unwrap_or_default();

        let sdk_version = app_json
            .get("expo")
            .and_then(|e| e.get("sdkVersion"))
            .and_then(|s| s.as_str())
            .unwrap_or("unknown")
            .to_string();

        // Check Metro config
        let metro_config = workspace_path.join("metro.config.js").exists()
            || workspace_path.join("metro.config.ts").exists();

        ProjectStatus::ExpoReady {
            sdk_version,
            metro_config,
            project_root: workspace_path.to_string_lossy().to_string(),
        }
    } else {
        ProjectStatus::ExpoMissingDeps {
            missing: vec!["app.json".to_string()],
        }
    }
}
```

---

## 2. 预览架构

### 2.1 组件关系

```
┌──────────────────────────────────────────────────────┐
│                   Frontend (React)                     │
│  ┌────────────────────────────────────────────────┐  │
│  │              PreviewPanel                       │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────────┐ │  │
│  │  │ WebView  │  │ QR Panel │  │ Log Viewer   │ │  │
│  │  │(iframe)  │  │          │  │              │ │  │
│  │  └──────────┘  └──────────┘  └──────────────┘ │  │
│  │  [Status] [Refresh] [Restart] [Stop]           │  │
│  └────────────────────────────────────────────────┘  │
└──────────────────────┬───────────────────────────────┘
                       │ Tauri IPC
┌──────────────────────┼───────────────────────────────┐
│                   Backend (Rust)                       │
│  ┌───────────────────┴──────────────────────────┐    │
│  │            PreviewManager                     │    │
│  │  ┌─────────────┐  ┌──────────────────────┐  │    │
│  │  │ ProcessMgr  │  │ UrlParser            │  │    │
│  │  │ (start/stop)│  │ (extract preview URL)│  │    │
│  │  └─────────────┘  └──────────────────────┘  │    │
│  │  ┌─────────────┐  ┌──────────────────────┐  │    │
│  │  │ StatusTracker│  │ LogStreamer          │  │    │
│  │  │ (state machine)│ (stdout/stderr → IPC)│  │    │
│  │  └─────────────┘  └──────────────────────┘  │    │
│  └─────────────────────────────────────────────┘    │
│                       │                               │
│              ┌────────▼────────┐                     │
│              │  Expo Dev Server │                     │
│              │  (child process) │                     │
│              └─────────────────┘                     │
└──────────────────────────────────────────────────────┘
```

### 2.2 预览状态机

```
Idle → Starting → Building → Ready → Error
  ↑        │          │        │       │
  └────────┴──────────┴────────┴───────┘
              (Restart / Stop)
```

```rust
// src-tauri/src/mobile_preview/state.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PreviewState {
    Idle,
    Starting { message: String },
    Building { progress: Option<u8> },
    Ready { preview_url: String, port: u16 },
    Error { message: String, recoverable: bool },
}
```

### 2.3 Expo Dev Server 启动

```rust
// src-tauri/src/mobile_preview/runtime.rs

use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use std::path::Path;

pub struct PreviewRuntime {
    process: Option<Child>,
    port: u16,
    state: PreviewState,
    log_tx: mpsc::Sender<PreviewLog>,
}

impl PreviewRuntime {
    pub fn new(port: u16, log_tx: mpsc::Sender<PreviewLog>) -> Self {
        Self {
            process: None,
            port,
            state: PreviewState::Idle,
            log_tx,
        }
    }

    pub async fn start(&mut self, project_root: &Path) -> Result<(), String> {
        self.state = PreviewState::Starting {
            message: "Starting Expo Dev Server...".to_string(),
        };

        let mut cmd = Command::new("npx");
        cmd.args(["expo", "start", "--port", &self.port.to_string(), "--web"])
            .current_dir(project_root)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let mut child = cmd.spawn()
            .map_err(|e| format!("Failed to start Expo: {}", e))?;

        // Capture stdout/stderr for log streaming and URL extraction
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let log_tx = self.log_tx.clone();
        let port = self.port;

        // Spawn log reader tasks
        tokio::spawn(async move {
            // Read stdout, look for "Your app is ready at:" or similar URL patterns
            // Emit PreviewLog events via log_tx
        });

        self.process = Some(child);
        self.state = PreviewState::Building { progress: Some(0) };

        Ok(())
    }

    pub async fn stop(&mut self) -> Result<(), String> {
        if let Some(mut child) = self.process.take() {
            child.kill().await.map_err(|e| e.to_string())?;
            child.wait().await.map_err(|e| e.to_string())?;
        }
        self.state = PreviewState::Idle;
        Ok(())
    }
}
```

### 2.4 URL 解析

Expo Dev Server 启动后输出类似：

```
Your Expo app is ready!
› Metro waiting on http://localhost:19000
› Scan the QR code above with Expo Go
```

解析逻辑：

```rust
fn extract_preview_url(line: &str) -> Option<String> {
    // Match patterns like "http://localhost:PORT" or "exp://IP:PORT"
    let re = regex::Regex::new(r"https?://localhost:\d+").ok()?;
    re.find(line).map(|m| m.as_str().to_string())
}
```

---

## 3. QR 码生成

### 3.1 方案选择

使用 `qrcode` Rust crate 在服务端生成 QR 码，返回 base64 PNG 给前端。

```rust
// src-tauri/src/mobile_preview/qr.rs

use qrcode::QrCode;

pub fn generate_qr_base64(url: &str) -> Result<String, String> {
    let code = QrCode::new(url.as_bytes())
        .map_err(|e| format!("Failed to generate QR: {}", e))?;

    let image = code.render::<qrcode::render::unicode::Dense1x2>()
        .dark_color(qrcode::render::unicode::Dense1x2::Dark)
        .light_color(qrcode::render::unicode::Dense1x2::Light)
        .build();

    // Or render as PNG for the WebView
    let png = code.render::<image::Luma<u8>>()
        .min_dimensions(200, 200)
        .build();

    // Convert to base64
    let mut buffer = Vec::new();
    png.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;

    Ok(format!("data:image/png;base64,{}", base64::encode(&buffer)))
}
```

### 3.2 IPC 命令

```rust
#[tauri::command]
pub async fn generate_preview_qr(url: String) -> Result<String, String> {
    generate_qr_base64(&url)
}
```

---

## 4. 安全约束

### 4.1 网络隔离

- Expo Dev Server 仅绑定 `127.0.0.1`（本地回环）
- 禁止 `--host` 参数暴露到外部网络
- 端口范围限制：19000-19999（Expo 默认范围）

### 4.2 WebView 沙箱

```html
<!-- WebView CSP -->
<meta
  http-equiv="Content-Security-Policy"
  content="default-src 'self' http://localhost:*;
           script-src 'self' 'unsafe-inline' http://localhost:*;
           style-src 'self' 'unsafe-inline' http://localhost:*;
           img-src 'self' data: blob: http://localhost:*;
           connect-src 'self' http://localhost:* ws://localhost:*;"
/>
```

### 4.3 URL 白名单

```rust
fn is_allowed_preview_url(url: &str) -> bool {
    url.starts_with("http://localhost:")
        || url.starts_with("http://127.0.0.1:")
        || url.starts_with("exp://localhost:")
        || url.starts_with("exp://127.0.0.1:")
}
```

---

## 5. Tauri IPC 命令

```rust
// src-tauri/src/commands/mobile_preview.rs

#[tauri::command]
pub async fn detect_mobile_project(
    workspace: String,
) -> Result<ProjectStatus, String> {
    Ok(detect_project(Path::new(&workspace)))
}

#[tauri::command]
pub async fn start_preview(
    project_root: String,
    state: State<'_, AppState>,
) -> Result<PreviewSession, String> {
    // Start Expo Dev Server, return session ID
}

#[tauri::command]
pub async fn stop_preview(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Stop Expo Dev Server
}

#[tauri::command]
pub async fn get_preview_status(
    session_id: String,
    state: State<'_, AppState>,
) -> Result<PreviewState, String> {
    // Return current preview state
}

#[tauri::command]
pub async fn get_preview_qr(
    url: String,
) -> Result<String, String> {
    generate_qr_base64(&url)
}
```

---

## 6. Cargo.toml 新增依赖

```toml
[dependencies]
# Mobile preview
qrcode = "0.14"
image = "0.25"
base64 = "0.22"
regex = "1"
```
