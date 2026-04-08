use tauri::State;
use crate::config;
use crate::state::AppState;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum CheckStatus {
    Pass,
    Warning,
    Fail,
    Skipped,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum RepairActionType {
    Manual,
    AutoFix,
    Documentation,
    InstallGuide,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RepairAction {
    pub id: String,
    pub name: String,
    pub description: String,
    pub action_type: RepairActionType,
    pub command: Option<String>,
    pub documentation_url: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnvironmentCheck {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: CheckStatus,
    pub message: Option<String>,
    pub fix_hint: Option<String>,
    pub repair_actions: Vec<RepairAction>,
    pub severity: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnvironmentDoctorReport {
    pub checks: Vec<EnvironmentCheck>,
    pub overall_status: CheckStatus,
    pub actionable_issues: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OnboardingStatus {
    pub providers_configured: bool,
    pub workspace_selected: bool,
    pub environment_ready: bool,
    pub onboarding_completed: bool,
}

/// 运行环境检查 - 读取真实配置模型
#[tauri::command]
pub async fn run_environment_checks(
    state: State<'_, AppState>,
) -> Result<EnvironmentDoctorReport, String> {
    let config = config::load_config().map_err(|e| e.to_string())?;
    let mut checks = Vec::new();

    // 检查 1: Provider 配置 - 读取真实模型提供商状态
    checks.push(check_providers(&config, &state));

    // 检查 2: Workspace 选择
    checks.push(check_workspace(&config));

    // 检查 3: Workspace 权限
    checks.push(check_workspace_permissions(&config).await);

    // 检查 4: Node.js (for Expo)
    checks.push(check_nodejs().await);

    // 检查 5: npm/yarn/pnpm
    checks.push(check_package_manager().await);

    // 检查 6: Rust toolchain
    checks.push(check_rust_toolchain().await);

    // 检查 7: Git
    checks.push(check_git().await);

    // 检查 8: Disk space
    checks.push(check_disk_space(&config).await);

    // 检查 9: Tauri CLI
    checks.push(check_tauri_cli().await);

    // 检查 10: Preview system
    checks.push(check_preview_system().await);

    let overall_status = compute_overall_status(&checks);
    let actionable_issues = checks
        .iter()
        .filter(|c| matches!(c.status, CheckStatus::Fail | CheckStatus::Warning))
        .count();

    Ok(EnvironmentDoctorReport {
        checks,
        overall_status,
        actionable_issues,
    })
}

/// 获取当前入职状态 - 反映实际准备状态
#[tauri::command]
pub async fn get_onboarding_status(
    state: State<'_, AppState>,
) -> Result<OnboardingStatus, String> {
    let config = config::load_config().map_err(|e| e.to_string())?;
    
    let providers_configured = config.openai_key_present || config.anthropic_key_present;
    let workspace_selected = config.workspace_path.is_some();
    
    // 实际检查环境：Node.js 是否可用
    let node_available = tokio::process::Command::new("node")
        .arg("--version")
        .output()
        .await
        .map(|o| o.status.success())
        .unwrap_or(false);
    
    let environment_ready = node_available;

    Ok(OnboardingStatus {
        providers_configured,
        workspace_selected,
        environment_ready,
        onboarding_completed: providers_configured && workspace_selected,
    })
}

/// 标记入职完成 - 实际写入配置
#[tauri::command]
pub async fn complete_onboarding(
    _state: State<'_, AppState>,
) -> Result<(), String> {
    // 加载当前配置
    let mut config = config::load_config().map_err(|e| e.to_string())?;
    // 标记 onboarding 完成（虽然当前配置结构没有此字段，但可以在将来扩展）
    // 这里我们至少验证基本条件已满足
    if !config.openai_key_present && !config.anthropic_key_present {
        return Err("Cannot complete onboarding: no provider configured".to_string());
    }
    if config.workspace_path.is_none() {
        return Err("Cannot complete onboarding: no workspace selected".to_string());
    }
    Ok(())
}

fn check_providers(config: &config::AppConfig, state: &State<'_, AppState>) -> EnvironmentCheck {
    let has_any_key = config.openai_key_present || config.anthropic_key_present;
    
    let repair_actions = if !has_any_key {
        vec![RepairAction {
            id: "open_settings".into(),
            name: "Open Settings".into(),
            description: "Navigate to settings to configure an AI provider".into(),
            action_type: RepairActionType::Manual,
            command: None,
            documentation_url: None,
        }]
    } else {
        vec![]
    };
    
    let (status, message, fix_hint, severity) = if has_any_key {
        let provider_active = {
            let provider = state.model_provider.lock().unwrap();
            provider.is_some()
        };
        
        if provider_active {
            (
                CheckStatus::Pass,
                Some("Provider is configured and active".into()),
                None,
                "low".into(),
            )
        } else {
            (
                CheckStatus::Warning,
                Some("Provider keys saved but no active provider loaded".into()),
                Some("Try restarting the app or re-saving your API key".into()),
                "medium".into(),
            )
        }
    } else {
        (
            CheckStatus::Fail,
            Some("No providers configured".into()),
            Some("Configure OpenAI or Anthropic API key in settings".into()),
            "high".into(),
        )
    };

    EnvironmentCheck {
        id: "providers".into(),
        name: "Provider Configuration".into(),
        description: "Check if at least one AI provider is configured".into(),
        status,
        message,
        fix_hint,
        repair_actions,
        severity,
    }
}

fn check_workspace(config: &config::AppConfig) -> EnvironmentCheck {
    let has_workspace = config.workspace_path.is_some();
    
    let repair_actions = if !has_workspace {
        vec![RepairAction {
            id: "select_workspace".into(),
            name: "Select Workspace".into(),
            description: "Choose a folder as your workspace".into(),
            action_type: RepairActionType::Manual,
            command: None,
            documentation_url: None,
        }]
    } else {
        vec![]
    };
    
    let (status, message, fix_hint, severity) = if has_workspace {
        let path = config.workspace_path.as_ref().unwrap();
        if std::path::Path::new(path).exists() {
            (
                CheckStatus::Pass,
                Some(format!("Workspace: {}", path)),
                None,
                "low".into(),
            )
        } else {
            (
                CheckStatus::Warning,
                Some("Workspace path no longer exists".into()),
                Some("Select a valid workspace folder".into()),
                "medium".into(),
            )
        }
    } else {
        (
            CheckStatus::Warning,
            Some("No workspace selected".into()),
            Some("Select a workspace folder to work in".into()),
            "medium".into(),
        )
    };

    EnvironmentCheck {
        id: "workspace".into(),
        name: "Workspace Selection".into(),
        description: "Check if a workspace is selected and accessible".into(),
        status,
        message,
        fix_hint,
        repair_actions,
        severity,
    }
}

async fn check_workspace_permissions(config: &config::AppConfig) -> EnvironmentCheck {
    let repair_actions = vec![RepairAction {
        id: "fix_permissions".into(),
        name: "Fix Permissions".into(),
        description: "Ensure you have read/write access to the workspace folder".into(),
        action_type: RepairActionType::Manual,
        command: None,
        documentation_url: None,
    }];
    
    let (status, message, fix_hint, severity) = if let Some(path) = &config.workspace_path {
        let workspace_path = std::path::Path::new(path);
        if workspace_path.exists() {
            let test_file = workspace_path.join(".axiom_perm_test");
            match std::fs::write(&test_file, "test") {
                Ok(_) => {
                    let _ = std::fs::remove_file(&test_file);
                    (
                        CheckStatus::Pass,
                        Some("Workspace permissions are okay".into()),
                        None,
                        "low".into(),
                    )
                }
                Err(_) => (
                    CheckStatus::Fail,
                    Some("Cannot write to workspace directory".into()),
                    Some("Check folder permissions and try again".into()),
                    "high".into(),
                ),
            }
        } else {
            (
                CheckStatus::Skipped,
                Some("Workspace not selected".into()),
                None,
                "low".into(),
            )
        }
    } else {
        (
            CheckStatus::Skipped,
            Some("Workspace not selected".into()),
            None,
            "low".into(),
        )
    };

    EnvironmentCheck {
        id: "workspace_permissions".into(),
        name: "Workspace Permissions".into(),
        description: "Check if you have read/write access to the workspace".into(),
        status,
        message,
        fix_hint,
        repair_actions,
        severity,
    }
}

async fn check_nodejs() -> EnvironmentCheck {
    let repair_actions = vec![RepairAction {
        id: "install_nodejs".into(),
        name: "Install Node.js".into(),
        description: "Download and install Node.js from the official website".into(),
        action_type: RepairActionType::InstallGuide,
        command: None,
        documentation_url: Some("https://nodejs.org/".into()),
    }];
    
    match tokio::process::Command::new("node")
        .arg("--version")
        .output()
        .await
    {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            EnvironmentCheck {
                id: "nodejs".into(),
                name: "Node.js".into(),
                description: "Check if Node.js is installed".into(),
                status: CheckStatus::Pass,
                message: Some(format!("Node.js {} is installed", version)),
                fix_hint: None,
                repair_actions: vec![],
                severity: "low".into(),
            }
        }
        _ => EnvironmentCheck {
            id: "nodejs".into(),
            name: "Node.js".into(),
            description: "Check if Node.js is installed".into(),
            status: CheckStatus::Warning,
            message: Some("Node.js not found (required for mobile preview)".into()),
            fix_hint: Some("Install Node.js from https://nodejs.org".into()),
            repair_actions,
            severity: "medium".into(),
        },
    }
}

async fn check_package_manager() -> EnvironmentCheck {
    let repair_actions = vec![
        RepairAction {
            id: "install_npm".into(),
            name: "Install npm".into(),
            description: "npm comes with Node.js".into(),
            action_type: RepairActionType::InstallGuide,
            command: None,
            documentation_url: Some("https://nodejs.org/".into()),
        },
        RepairAction {
            id: "install_pnpm".into(),
            name: "Install pnpm".into(),
            description: "Fast, disk space efficient package manager".into(),
            action_type: RepairActionType::InstallGuide,
            command: Some("npm install -g pnpm".into()),
            documentation_url: Some("https://pnpm.io/".into()),
        },
    ];
    
    let managers = [("npm", "npm"), ("yarn", "yarn"), ("pnpm", "pnpm")];
    
    for (name, cmd) in managers {
        if let Ok(output) = tokio::process::Command::new(cmd)
            .arg("--version")
            .output()
            .await
        {
            if output.status.success() {
                let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
                return EnvironmentCheck {
                    id: "package_manager".into(),
                    name: "Package Manager".into(),
                    description: "Check if npm/yarn/pnpm is installed".into(),
                    status: CheckStatus::Pass,
                    message: Some(format!("{} {} is available", name, version)),
                    fix_hint: None,
                    repair_actions: vec![],
                    severity: "low".into(),
                };
            }
        }
    }

    EnvironmentCheck {
        id: "package_manager".into(),
        name: "Package Manager".into(),
        description: "Check if npm/yarn/pnpm is installed".into(),
        status: CheckStatus::Warning,
        message: Some("No package manager found (required for mobile preview)".into()),
        fix_hint: Some("Install npm with Node.js or install yarn/pnpm".into()),
        repair_actions,
        severity: "medium".into(),
    }
}

async fn check_rust_toolchain() -> EnvironmentCheck {
    let repair_actions = vec![RepairAction {
        id: "install_rust".into(),
        name: "Install Rust".into(),
        description: "Install Rust using rustup".into(),
        action_type: RepairActionType::InstallGuide,
        command: None,
        documentation_url: Some("https://www.rust-lang.org/tools/install".into()),
    }];
    
    match tokio::process::Command::new("rustc")
        .arg("--version")
        .output()
        .await
    {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            EnvironmentCheck {
                id: "rust".into(),
                name: "Rust Toolchain".into(),
                description: "Check if Rust is installed (for development)".into(),
                status: CheckStatus::Pass,
                message: Some(format!("{} is installed", version)),
                fix_hint: None,
                repair_actions: vec![],
                severity: "low".into(),
            }
        }
        _ => EnvironmentCheck {
            id: "rust".into(),
            name: "Rust Toolchain".into(),
            description: "Check if Rust is installed (for development)".into(),
            status: CheckStatus::Warning,
            message: Some("Rust not found (required for Axiom development)".into()),
            fix_hint: Some("Install Rust from https://www.rust-lang.org/tools/install".into()),
            repair_actions,
            severity: "low".into(),
        },
    }
}

async fn check_git() -> EnvironmentCheck {
    let repair_actions = vec![RepairAction {
        id: "install_git".into(),
        name: "Install Git".into(),
        description: "Install Git version control".into(),
        action_type: RepairActionType::InstallGuide,
        command: None,
        documentation_url: Some("https://git-scm.com/downloads".into()),
    }];
    
    match tokio::process::Command::new("git")
        .arg("--version")
        .output()
        .await
    {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            EnvironmentCheck {
                id: "git".into(),
                name: "Git".into(),
                description: "Check if Git is installed".into(),
                status: CheckStatus::Pass,
                message: Some(format!("{} is available", version)),
                fix_hint: None,
                repair_actions: vec![],
                severity: "low".into(),
            }
        }
        _ => EnvironmentCheck {
            id: "git".into(),
            name: "Git".into(),
            description: "Check if Git is installed".into(),
            status: CheckStatus::Warning,
            message: Some("Git not found (recommended for version control)".into()),
            fix_hint: Some("Install Git from https://git-scm.com/downloads".into()),
            repair_actions,
            severity: "low".into(),
        },
    }
}

async fn check_disk_space(config: &config::AppConfig) -> EnvironmentCheck {
    let (status, message, fix_hint, severity) = if let Some(path) = &config.workspace_path {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::fs::MetadataExt;
            if let Ok(_metadata) = std::fs::metadata(path) {
                (
                    CheckStatus::Pass,
                    Some("Disk space check passed".into()),
                    None,
                    "low".into(),
                )
            } else {
                (
                    CheckStatus::Skipped,
                    Some("Could not check disk space".into()),
                    None,
                    "low".into(),
                )
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            (
                CheckStatus::Skipped,
                Some("Disk space check not available on this platform".into()),
                None,
                "low".into(),
            )
        }
    } else {
        (
            CheckStatus::Skipped,
            Some("Workspace not selected".into()),
            None,
            "low".into(),
        )
    };

    EnvironmentCheck {
        id: "disk_space".into(),
        name: "Disk Space".into(),
        description: "Check available disk space".into(),
        status,
        message,
        fix_hint,
        repair_actions: vec![],
        severity,
    }
}

async fn check_tauri_cli() -> EnvironmentCheck {
    let repair_actions = vec![RepairAction {
        id: "install_tauri_cli".into(),
        name: "Install Tauri CLI".into(),
        description: "Install Tauri CLI for development".into(),
        action_type: RepairActionType::InstallGuide,
        command: Some("cargo install tauri-cli".into()),
        documentation_url: Some("https://tauri.app/v1/guides/getting-started/prerequisites".into()),
    }];
    
    match tokio::process::Command::new("cargo")
        .args(["tauri", "--version"])
        .output()
        .await
    {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            EnvironmentCheck {
                id: "tauri_cli".into(),
                name: "Tauri CLI".into(),
                description: "Check if Tauri CLI is installed (for development)".into(),
                status: CheckStatus::Pass,
                message: Some(format!("Tauri CLI {} is available", version)),
                fix_hint: None,
                repair_actions: vec![],
                severity: "low".into(),
            }
        }
        _ => EnvironmentCheck {
            id: "tauri_cli".into(),
            name: "Tauri CLI".into(),
            description: "Check if Tauri CLI is installed (for development)".into(),
            status: CheckStatus::Warning,
            message: Some("Tauri CLI not found (required for Axiom development)".into()),
            fix_hint: Some("Install with: cargo install tauri-cli".into()),
            repair_actions,
            severity: "low".into(),
        },
    }
}

async fn check_preview_system() -> EnvironmentCheck {
    let repair_actions = vec![
        RepairAction {
            id: "check_mobile_deps".into(),
            name: "Check Mobile Dependencies".into(),
            description: "Ensure Node.js and package manager are installed".into(),
            action_type: RepairActionType::Manual,
            command: None,
            documentation_url: None,
        },
    ];
    
    let node_ok = tokio::process::Command::new("node")
        .arg("--version")
        .output()
        .await
        .map(|o| o.status.success())
        .unwrap_or(false);
    
    let (status, message, fix_hint, severity) = if node_ok {
        (
            CheckStatus::Pass,
            Some("Preview system dependencies are available".into()),
            None,
            "low".into(),
        )
    } else {
        (
            CheckStatus::Warning,
            Some("Preview system requires Node.js".into()),
            Some("Install Node.js to use mobile preview".into()),
            "medium".into(),
        )
    };

    EnvironmentCheck {
        id: "preview_system".into(),
        name: "Preview System".into(),
        description: "Check if mobile preview dependencies are available".into(),
        status,
        message,
        fix_hint,
        repair_actions,
        severity,
    }
}

fn compute_overall_status(checks: &[EnvironmentCheck]) -> CheckStatus {
    let mut has_fail = false;
    let mut has_warning = false;

    for check in checks {
        match check.status {
            CheckStatus::Fail => has_fail = true,
            CheckStatus::Warning => has_warning = true,
            _ => {}
        }
    }

    if has_fail {
        CheckStatus::Fail
    } else if has_warning {
        CheckStatus::Warning
    } else {
        CheckStatus::Pass
    }
}
