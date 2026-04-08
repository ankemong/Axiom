use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::State;

use crate::packages::{
    InstalledPackage, PackageDependency, PackageManifest, PackageManager, PackageType,
    PackageVersion, TrustLevel,
};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallPackageRequest {
    pub source_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePackageRequest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub package_type: String,
    pub description: String,
    pub author_name: String,
    pub author_email: Option<String>,
    pub license: String,
    pub main: String,
}

/// Install a package from a local directory
#[tauri::command]
pub async fn install_package(
    request: InstallPackageRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let source_path = PathBuf::from(&request.source_path);
    state
        .package_manager
        .install_from_dir(&source_path)
        .await
        .map_err(|e| format!("Failed to install package: {}", e))
}

/// Uninstall a package
#[tauri::command]
pub async fn uninstall_package(
    package_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .package_manager
        .uninstall(&package_id)
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to uninstall package: {}", e))
}

/// Enable a package
#[tauri::command]
pub async fn enable_package(
    package_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .package_manager
        .enable(&package_id)
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to enable package: {}", e))
}

/// Disable a package
#[tauri::command]
pub async fn disable_package(
    package_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .package_manager
        .disable(&package_id)
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to disable package: {}", e))
}

/// Get a package by ID
#[tauri::command]
pub async fn get_package(
    package_id: String,
    state: State<'_, AppState>,
) -> Result<Option<InstalledPackage>, String> {
    Ok(state.package_manager.get(&package_id).await)
}

/// List all packages
#[tauri::command]
pub async fn list_packages(state: State<'_, AppState>) -> Result<Vec<InstalledPackage>, String> {
    Ok(state.package_manager.list().await)
}

/// List packages by type
#[tauri::command]
pub async fn list_packages_by_type(
    package_type: String,
    state: State<'_, AppState>,
) -> Result<Vec<InstalledPackage>, String> {
    let pkg_type = match package_type.as_str() {
        "skill" => PackageType::Skill,
        "prompt" => PackageType::Prompt,
        "agent" => PackageType::Agent,
        "hook" => PackageType::Hook,
        "integration" => PackageType::Integration,
        _ => return Err(format!("Unknown package type: {}", package_type)),
    };
    Ok(state.package_manager.list_by_type(pkg_type).await)
}

/// List enabled packages
#[tauri::command]
pub async fn list_enabled_packages(
    state: State<'_, AppState>,
) -> Result<Vec<InstalledPackage>, String> {
    Ok(state.package_manager.list_enabled().await)
}

/// Configure a package
#[tauri::command]
pub async fn configure_package(
    package_id: String,
    config: serde_json::Value,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    state
        .package_manager
        .configure(&package_id, config)
        .await
        .map(|()| true)
        .map_err(|e| format!("Failed to configure package: {}", e))
}

/// Create a new package scaffold
#[tauri::command]
pub async fn create_package(
    request: CreatePackageRequest,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let package_type = match request.package_type.as_str() {
        "skill" => PackageType::Skill,
        "prompt" => PackageType::Prompt,
        "agent" => PackageType::Agent,
        "hook" => PackageType::Hook,
        "integration" => PackageType::Integration,
        _ => return Err(format!("Unknown package type: {}", request.package_type)),
    };

    let version = PackageVersion::parse(&request.version)
        .map_err(|e| format!("Invalid version: {}", e))?;

    // Create default content based on package type (before moving package_type into manifest)
    let default_content = match package_type {
        PackageType::Skill => r#"// Axiom Skill Package
// Export your skill implementation here

export function execute(context) {
  // Your skill logic here
  return { success: true };
}

export default { execute };
"#,
        PackageType::Prompt => r#"// Axiom Prompt Package
// Export your prompt templates here

export const templates = {
  default: "Your prompt template here",
};

export default templates;
"#,
        PackageType::Agent => r#"// Axiom Agent Package
// Export your agent configuration here

export const agentConfig = {
  name: "Custom Agent",
  description: "Agent description",
  systemPrompt: "You are a helpful assistant.",
};

export default agentConfig;
"#,
        PackageType::Hook => r#"// Axiom Hook Package
// Export your event hooks here

export const hooks = {
  onFileSave: async (context) => {
    console.log("File saved:", context.path);
  },
};

export default hooks;
"#,
        PackageType::Integration => r#"// Axiom Integration Package
// Export your integration here

export function connect(config) {
  // Initialize connection
  return { connected: true };
}

export default { connect };
"#,
    };

    let manifest = PackageManifest {
        id: request.id,
        name: request.name,
        version,
        package_type,
        description: request.description,
        author: crate::packages::PackageAuthor {
            name: request.author_name,
            email: request.author_email,
            url: None,
        },
        keywords: vec![],
        homepage: None,
        repository: None,
        license: request.license,
        trust_level: TrustLevel::Local,
        signature: None,
        public_key: None,
        dependencies: vec![],
        main: request.main,
        exports: std::collections::HashMap::new(),
        config_schema: None,
        default_config: None,
        permissions: vec![],
        axiom_version: None,
        extension_points: vec![],
        metadata: std::collections::HashMap::new(),
    };

    // Create package directory
    let packages_dir = state.package_manager.packages_dir().clone();
    let package_dir = packages_dir.join(&manifest.id);

    std::fs::create_dir_all(&package_dir)
        .map_err(|e| format!("Failed to create package directory: {}", e))?;

    // Write manifest
    let manifest_path = package_dir.join("axiom.json");
    let manifest_content = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed to serialize manifest: {}", e))?;

    std::fs::write(&manifest_path, manifest_content)
        .map_err(|e| format!("Failed to write manifest: {}", e))?;

    // Create main entry point
    let main_path = package_dir.join(&manifest.main);
    if let Some(parent) = main_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create main directory: {}", e))?;
    }

    std::fs::write(&main_path, default_content)
        .map_err(|e| format!("Failed to write main file: {}", e))?;

    Ok(manifest.id)
}

/// Get package statistics
#[tauri::command]
pub async fn get_package_stats(
    state: State<'_, AppState>,
) -> Result<PackageStats, String> {
    let packages = state.package_manager.list().await;
    
    let mut stats = PackageStats::default();
    stats.total = packages.len();
    
    for pkg in &packages {
        stats.enabled += if pkg.enabled { 1 } else { 0 };
        match pkg.manifest.package_type {
            PackageType::Skill => stats.skills += 1,
            PackageType::Prompt => stats.prompts += 1,
            PackageType::Agent => stats.agents += 1,
            PackageType::Hook => stats.hooks += 1,
            PackageType::Integration => stats.integrations += 1,
        }
        match pkg.manifest.trust_level {
            TrustLevel::Official => stats.official += 1,
            TrustLevel::Verified => stats.verified += 1,
            TrustLevel::Community => stats.community += 1,
            TrustLevel::Local => stats.local += 1,
            TrustLevel::Untrusted => stats.untrusted += 1,
        }
    }
    
    Ok(stats)
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PackageStats {
    pub total: usize,
    pub enabled: usize,
    pub skills: usize,
    pub prompts: usize,
    pub agents: usize,
    pub hooks: usize,
    pub integrations: usize,
    pub official: usize,
    pub verified: usize,
    pub community: usize,
    pub local: usize,
    pub untrusted: usize,
}
