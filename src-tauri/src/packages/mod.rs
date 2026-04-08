use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Package types supported by the system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PackageType {
    /// A skill package - extends AI capabilities
    Skill,
    /// A prompt template package
    Prompt,
    /// An agent personality/behavior package
    Agent,
    /// A hook package - extends event handling
    Hook,
    /// An integration package - connects to external services
    Integration,
}

impl PackageType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Prompt => "prompt",
            Self::Agent => "agent",
            Self::Hook => "hook",
            Self::Integration => "integration",
        }
    }
}

/// Trust level for packages
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TrustLevel {
    /// Official packages from the Axiom team
    Official,
    /// Verified packages from trusted publishers
    Verified,
    /// Community packages with no verification
    #[default]
    Community,
    /// Local packages installed manually
    Local,
    /// Untrusted packages
    Untrusted,
}

/// Package version following semver
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PackageVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre: Option<String>,
    pub build: Option<String>,
}

impl PackageVersion {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
            pre: None,
            build: None,
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        let s = s.trim_start_matches('v');
        let parts: Vec<&str> = s.split('.').collect();
        
        if parts.len() < 3 {
            anyhow::bail!("Invalid version format: {}", s);
        }

        let major = parts[0].parse()?;
        let minor = parts[1].parse()?;
        
        let (patch, pre, build) = if parts[2].contains('-') {
            let patch_parts: Vec<&str> = parts[2].splitn(2, '-').collect();
            let patch = patch_parts[0].parse()?;
            let pre = Some(patch_parts[1].to_string());
            (patch, pre, None)
        } else if parts[2].contains('+') {
            let patch_parts: Vec<&str> = parts[2].splitn(2, '+').collect();
            let patch = patch_parts[0].parse()?;
            let build = Some(patch_parts[1].to_string());
            (patch, None, build)
        } else {
            (parts[2].parse()?, None, None)
        };

        Ok(Self {
            major,
            minor,
            patch,
            pre,
            build,
        })
    }

    pub fn to_string(&self) -> String {
        let mut s = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if let Some(pre) = &self.pre {
            s.push_str(&format!("-{}", pre));
        }
        if let Some(build) = &self.build {
            s.push_str(&format!("+{}", build));
        }
        s
    }

    pub fn is_compatible_with(&self, other: &Self) -> bool {
        // Major version must match for compatibility
        self.major == other.major && self >= other
    }
}

impl PartialOrd for PackageVersion {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PackageVersion {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.major.cmp(&other.major) {
            std::cmp::Ordering::Equal => match self.minor.cmp(&other.minor) {
                std::cmp::Ordering::Equal => self.patch.cmp(&other.patch),
                other => other,
            },
            other => other,
        }
    }
}

/// Package author information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageAuthor {
    pub name: String,
    pub email: Option<String>,
    pub url: Option<String>,
}

/// Package dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDependency {
    pub package_id: String,
    pub version: String,
    pub optional: bool,
}

/// Package manifest (axiom.json)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageManifest {
    /// Unique package identifier (e.g., "com.example.my-skill")
    pub id: String,
    
    /// Human-readable name
    pub name: String,
    
    /// Package version
    pub version: PackageVersion,
    
    /// Package type
    pub package_type: PackageType,
    
    /// Description
    pub description: String,
    
    /// Author information
    pub author: PackageAuthor,
    
    /// Keywords for search
    #[serde(default)]
    pub keywords: Vec<String>,
    
    /// Homepage URL
    pub homepage: Option<String>,
    
    /// Repository URL
    pub repository: Option<String>,
    
    /// License identifier (e.g., "MIT", "Apache-2.0")
    pub license: String,
    
    /// Trust level
    #[serde(default)]
    pub trust_level: TrustLevel,
    
    /// Digital signature (for verified packages)
    pub signature: Option<String>,
    
    /// Public key for signature verification
    pub public_key: Option<String>,
    
    /// Dependencies
    #[serde(default)]
    pub dependencies: Vec<PackageDependency>,
    
    /// Main entry point (relative path)
    pub main: String,
    
    /// Additional entry points
    #[serde(default)]
    pub exports: HashMap<String, String>,
    
    /// Configuration schema
    pub config_schema: Option<serde_json::Value>,
    
    /// Default configuration
    pub default_config: Option<serde_json::Value>,
    
    /// Required permissions
    #[serde(default)]
    pub permissions: Vec<String>,
    
    /// Compatible Axiom version range
    pub axiom_version: Option<String>,
    
    /// Extension points
    #[serde(default)]
    pub extension_points: Vec<ExtensionPoint>,
    
    /// Custom metadata
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Extension point definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionPoint {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub interface: String,
    pub priority: Option<i32>,
}

/// Installed package with runtime state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub manifest: PackageManifest,
    pub install_path: PathBuf,
    pub installed_at: String,
    pub enabled: bool,
    pub config: Option<serde_json::Value>,
    pub last_updated: String,
}

/// Package manager for installing, updating, and managing packages
pub struct PackageManager {
    packages: Arc<RwLock<HashMap<String, InstalledPackage>>>,
    packages_dir: PathBuf,
}

impl PackageManager {
    pub fn new(packages_dir: PathBuf) -> Self {
        Self {
            packages: Arc::new(RwLock::new(HashMap::new())),
            packages_dir,
        }
    }

    /// Get the packages directory
    pub fn packages_dir(&self) -> &PathBuf {
        &self.packages_dir
    }

    /// Install a package from a directory
    pub async fn install_from_dir(&self, source_dir: &PathBuf) -> Result<String> {
        // Read manifest
        let manifest_path = source_dir.join("axiom.json");
        let manifest_content = tokio::fs::read_to_string(&manifest_path).await?;
        let manifest: PackageManifest = serde_json::from_str(&manifest_content)?;

        // Validate manifest
        self.validate_manifest(&manifest)?;

        // Check dependencies
        self.check_dependencies(&manifest).await?;

        // Copy to packages directory
        let install_path = self.packages_dir.join(&manifest.id);
        if install_path.exists() {
            tokio::fs::remove_dir_all(&install_path).await?;
        }
        
        self.copy_dir_all(source_dir, &install_path).await?;

        // Create installed package record
        let installed = InstalledPackage {
            manifest: manifest.clone(),
            install_path,
            installed_at: chrono::Utc::now().to_rfc3339(),
            enabled: true,
            config: manifest.default_config.clone(),
            last_updated: chrono::Utc::now().to_rfc3339(),
        };

        // Register
        {
            let mut packages = self.packages.write().await;
            packages.insert(manifest.id.clone(), installed);
        }

        Ok(manifest.id)
    }

    /// Uninstall a package
    pub async fn uninstall(&self, package_id: &str) -> Result<()> {
        let installed = {
            let packages = self.packages.read().await;
            packages.get(package_id).cloned()
        };

        if let Some(installed) = installed {
            // Check if other packages depend on this one
            let dependents = self.get_dependents(package_id).await?;
            if !dependents.is_empty() {
                anyhow::bail!(
                    "Cannot uninstall: {} package(s) depend on this package: {}",
                    dependents.len(),
                    dependents.join(", ")
                );
            }

            // Remove from disk
            if installed.install_path.exists() {
                tokio::fs::remove_dir_all(&installed.install_path).await?;
            }

            // Unregister
            let mut packages = self.packages.write().await;
            packages.remove(package_id);
        }

        Ok(())
    }

    /// Enable a package
    pub async fn enable(&self, package_id: &str) -> Result<()> {
        let mut packages = self.packages.write().await;
        if let Some(installed) = packages.get_mut(package_id) {
            installed.enabled = true;
        } else {
            anyhow::bail!("Package not found: {}", package_id);
        }
        Ok(())
    }

    /// Disable a package
    pub async fn disable(&self, package_id: &str) -> Result<()> {
        let mut packages = self.packages.write().await;
        if let Some(installed) = packages.get_mut(package_id) {
            installed.enabled = false;
        } else {
            anyhow::bail!("Package not found: {}", package_id);
        }
        Ok(())
    }

    /// Get a package by ID
    pub async fn get(&self, package_id: &str) -> Option<InstalledPackage> {
        let packages = self.packages.read().await;
        packages.get(package_id).cloned()
    }

    /// List all packages
    pub async fn list(&self) -> Vec<InstalledPackage> {
        let packages = self.packages.read().await;
        packages.values().cloned().collect()
    }

    /// List packages by type
    pub async fn list_by_type(&self, package_type: PackageType) -> Vec<InstalledPackage> {
        let packages = self.packages.read().await;
        packages
            .values()
            .filter(|p| p.manifest.package_type == package_type)
            .cloned()
            .collect()
    }

    /// List enabled packages
    pub async fn list_enabled(&self) -> Vec<InstalledPackage> {
        let packages = self.packages.read().await;
        packages
            .values()
            .filter(|p| p.enabled)
            .cloned()
            .collect()
    }

    /// Update package configuration
    pub async fn configure(&self, package_id: &str, config: serde_json::Value) -> Result<()> {
        let mut packages = self.packages.write().await;
        if let Some(installed) = packages.get_mut(package_id) {
            installed.config = Some(config);
            installed.last_updated = chrono::Utc::now().to_rfc3339();
        } else {
            anyhow::bail!("Package not found: {}", package_id);
        }
        Ok(())
    }

    /// Get packages that depend on a given package
    async fn get_dependents(&self, package_id: &str) -> Result<Vec<String>> {
        let packages = self.packages.read().await;
        let mut dependents = Vec::new();
        
        for (id, installed) in packages.iter() {
            for dep in &installed.manifest.dependencies {
                if dep.package_id == package_id {
                    dependents.push(id.clone());
                }
            }
        }
        
        Ok(dependents)
    }

    /// Validate a package manifest
    fn validate_manifest(&self, manifest: &PackageManifest) -> Result<()> {
        // Validate ID format
        if !manifest.id.contains('.') {
            anyhow::bail!("Package ID must be in reverse domain format (e.g., com.example.package)");
        }

        // Validate main entry exists
        if manifest.main.is_empty() {
            anyhow::bail!("Package must have a main entry point");
        }

        // Validate required fields
        if manifest.name.is_empty() {
            anyhow::bail!("Package name is required");
        }
        if manifest.description.is_empty() {
            anyhow::bail!("Package description is required");
        }
        if manifest.license.is_empty() {
            anyhow::bail!("Package license is required");
        }

        Ok(())
    }

    /// Check if dependencies are satisfied
    async fn check_dependencies(&self, manifest: &PackageManifest) -> Result<()> {
        let packages = self.packages.read().await;
        
        for dep in &manifest.dependencies {
            if dep.optional {
                continue;
            }
            
            let installed = packages.get(&dep.package_id);
            if installed.is_none() {
                anyhow::bail!("Missing required dependency: {}", dep.package_id);
            }
            
            // Could add version compatibility check here
        }
        
        Ok(())
    }

    /// Copy directory recursively
    fn copy_dir_all<'a>(&'a self, src: &'a PathBuf, dst: &'a PathBuf) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            tokio::fs::create_dir_all(dst).await?;
            
            let mut entries = tokio::fs::read_dir(src).await?;
            while let Some(entry) = entries.next_entry().await? {
                let entry_path = entry.path();
                let dest_path = dst.join(entry.file_name());
                
                if entry_path.is_dir() {
                    self.copy_dir_all(&entry_path, &dest_path).await?;
                } else {
                    tokio::fs::copy(&entry_path, &dest_path).await?;
                }
            }
            
            Ok(())
        })
    }

    /// Load packages from disk on startup
    pub async fn load_packages(&self) -> Result<()> {
        if !self.packages_dir.exists() {
            tokio::fs::create_dir_all(&self.packages_dir).await?;
            return Ok(());
        }

        let mut entries = tokio::fs::read_dir(&self.packages_dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.is_dir() {
                let manifest_path = path.join("axiom.json");
                if manifest_path.exists() {
                    match self.load_installed_package(&path).await {
                        Ok(installed) => {
                            let mut packages = self.packages.write().await;
                            packages.insert(installed.manifest.id.clone(), installed);
                        }
                        Err(e) => {
                            log::warn!("Failed to load package at {:?}: {}", path, e);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Load an installed package from disk
    async fn load_installed_package(&self, path: &PathBuf) -> Result<InstalledPackage> {
        let manifest_path = path.join("axiom.json");
        let manifest_content = tokio::fs::read_to_string(&manifest_path).await?;
        let manifest: PackageManifest = serde_json::from_str(&manifest_content)?;

        // Try to load saved config
        let config_path = path.join("config.json");
        let config = if config_path.exists() {
            let config_content = tokio::fs::read_to_string(&config_path).await?;
            Some(serde_json::from_str(&config_content)?)
        } else {
            manifest.default_config.clone()
        };

        // Try to load state
        let state_path = path.join("state.json");
        let (enabled, installed_at, last_updated) = if state_path.exists() {
            let state_content = tokio::fs::read_to_string(&state_path).await?;
            let state: PackageState = serde_json::from_str(&state_content)?;
            (state.enabled, state.installed_at, state.last_updated)
        } else {
            (true, chrono::Utc::now().to_rfc3339(), chrono::Utc::now().to_rfc3339())
        };

        Ok(InstalledPackage {
            manifest,
            install_path: path.clone(),
            installed_at,
            enabled,
            config,
            last_updated,
        })
    }

    /// Save package state to disk
    pub async fn save_state(&self, package_id: &str) -> Result<()> {
        let packages = self.packages.read().await;
        if let Some(installed) = packages.get(package_id) {
            let state = PackageState {
                enabled: installed.enabled,
                installed_at: installed.installed_at.clone(),
                last_updated: installed.last_updated.clone(),
            };
            
            let state_path = installed.install_path.join("state.json");
            let state_content = serde_json::to_string_pretty(&state)?;
            tokio::fs::write(&state_path, state_content).await?;

            if let Some(config) = &installed.config {
                let config_path = installed.install_path.join("config.json");
                let config_content = serde_json::to_string_pretty(config)?;
                tokio::fs::write(&config_path, config_content).await?;
            }
        }
        Ok(())
    }
}

/// Package state for persistence
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PackageState {
    enabled: bool,
    installed_at: String,
    last_updated: String,
}

impl Default for PackageManager {
    fn default() -> Self {
        Self::new(PathBuf::from("packages"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_version_parse() {
        let v = PackageVersion::parse("1.2.3").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 2);
        assert_eq!(v.patch, 3);
    }

    #[test]
    fn test_package_version_with_pre() {
        let v = PackageVersion::parse("1.2.3-beta.1").unwrap();
        assert_eq!(v.pre, Some("beta.1".to_string()));
    }

    #[test]
    fn test_package_version_with_build() {
        let v = PackageVersion::parse("1.2.3+build.123").unwrap();
        assert_eq!(v.build, Some("build.123".to_string()));
    }

    #[test]
    fn test_package_version_comparison() {
        let v1 = PackageVersion::new(1, 0, 0);
        let v2 = PackageVersion::new(1, 1, 0);
        let v3 = PackageVersion::new(2, 0, 0);
        
        assert!(v2 > v1);
        assert!(v3 > v2);
        assert!(v1 < v2);
    }

    #[test]
    fn test_package_version_compatibility() {
        let v1 = PackageVersion::new(1, 2, 0);
        let v2 = PackageVersion::new(1, 3, 0);
        let v3 = PackageVersion::new(2, 0, 0);
        
        assert!(v2.is_compatible_with(&v1));
        assert!(!v3.is_compatible_with(&v1));
    }

    #[tokio::test]
    async fn test_package_manager_new() {
        let manager = PackageManager::new(PathBuf::from("/tmp/test-packages"));
        assert_eq!(manager.list().await.len(), 0);
    }

    #[test]
    fn test_package_type_as_str() {
        assert_eq!(PackageType::Skill.as_str(), "skill");
        assert_eq!(PackageType::Agent.as_str(), "agent");
    }

    #[test]
    fn test_trust_level_default() {
        let level = TrustLevel::default();
        assert_eq!(level, TrustLevel::Community);
    }
}
