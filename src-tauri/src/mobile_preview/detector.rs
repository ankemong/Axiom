use serde::{Deserialize, Serialize};
use std::path::Path;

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
    // Check for app.json / app.config.js / app.config.ts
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
        Err(e) => return ProjectStatus::Error {
            message: format!("Invalid package.json: {}", e),
        },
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    fn create_file(dir: &Path, name: &str, content: &str) {
        fs::write(dir.join(name), content).unwrap();
    }

    #[test]
    fn test_no_mobile_project_empty_dir() {
        let dir = TempDir::new().unwrap();
        let status = detect_project(dir.path());
        assert!(matches!(status, ProjectStatus::NoMobileProject));
    }

    #[test]
    fn test_no_mobile_project_nonexistent() {
        let status = detect_project(Path::new("/nonexistent/path/xyz"));
        assert!(matches!(status, ProjectStatus::NoMobileProject));
    }

    #[test]
    fn test_app_json_without_package_json() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", r#"{"expo": {"sdkVersion": "49.0.0"}}"#);

        let status = detect_project(dir.path());
        assert!(matches!(status, ProjectStatus::NoMobileProject));
    }

    #[test]
    fn test_package_json_without_expo_dep() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", "{}");
        create_file(dir.path(), "package.json", r#"{"dependencies": {"react": "18.2.0"}}"#);

        let status = detect_project(dir.path());
        assert!(matches!(status, ProjectStatus::ExpoMissingDeps { .. }));
        if let ProjectStatus::ExpoMissingDeps { missing } = status {
            assert!(missing.contains(&"expo".to_string()));
        }
    }

    #[test]
    fn test_expo_ready_with_dependencies() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", r#"{"expo": {"sdkVersion": "49.0.0"}}"#);
        create_file(
            dir.path(),
            "package.json",
            r#"{"dependencies": {"expo": "~49.0.0", "react": "18.2.0"}}"#,
        );

        let status = detect_project(dir.path());
        assert!(matches!(status, ProjectStatus::ExpoReady { .. }));
        if let ProjectStatus::ExpoReady { sdk_version, metro_config, project_root } = status {
            assert_eq!(sdk_version, "49.0.0");
            assert!(!metro_config);
            assert!(!project_root.is_empty());
        }
    }

    #[test]
    fn test_expo_ready_with_dev_dependencies() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", r#"{"expo": {"sdkVersion": "50.0.0"}}"#);
        create_file(
            dir.path(),
            "package.json",
            r#"{"devDependencies": {"expo": "~50.0.0"}}"#,
        );

        let status = detect_project(dir.path());
        assert!(matches!(status, ProjectStatus::ExpoReady { .. }));
    }

    #[test]
    fn test_expo_ready_with_metro_config_js() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", r#"{"expo": {"sdkVersion": "49.0.0"}}"#);
        create_file(dir.path(), "package.json", r#"{"dependencies": {"expo": "~49.0.0"}}"#);
        create_file(dir.path(), "metro.config.js", "module.exports = {};");

        let status = detect_project(dir.path());
        if let ProjectStatus::ExpoReady { metro_config, .. } = status {
            assert!(metro_config);
        }
    }

    #[test]
    fn test_expo_ready_with_metro_config_ts() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", r#"{"expo": {"sdkVersion": "49.0.0"}}"#);
        create_file(dir.path(), "package.json", r#"{"dependencies": {"expo": "~49.0.0"}}"#);
        create_file(dir.path(), "metro.config.ts", "export default {};");

        let status = detect_project(dir.path());
        if let ProjectStatus::ExpoReady { metro_config, .. } = status {
            assert!(metro_config);
        }
    }

    #[test]
    fn test_app_config_js_detected() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.config.js", "export default {};");
        create_file(dir.path(), "package.json", r#"{"dependencies": {"expo": "~49.0.0"}}"#);

        // app.config.js exists but no app.json for sdk version reading
        let status = detect_project(dir.path());
        // Should not be NoMobileProject since app.config.js exists
        assert!(!matches!(status, ProjectStatus::NoMobileProject));
    }

    #[test]
    fn test_app_config_ts_detected() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.config.ts", "export default {};");
        create_file(dir.path(), "package.json", r#"{"dependencies": {"expo": "~49.0.0"}}"#);

        let status = detect_project(dir.path());
        assert!(!matches!(status, ProjectStatus::NoMobileProject));
    }

    #[test]
    fn test_invalid_package_json() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", "{}");
        create_file(dir.path(), "package.json", "not valid json {{{");

        let status = detect_project(dir.path());
        assert!(matches!(status, ProjectStatus::Error { .. }));
    }

    #[test]
    fn test_unknown_sdk_version_when_app_json_missing_expo_key() {
        let dir = TempDir::new().unwrap();
        create_file(dir.path(), "app.json", "{}");
        create_file(dir.path(), "package.json", r#"{"dependencies": {"expo": "~49.0.0"}}"#);

        let status = detect_project(dir.path());
        if let ProjectStatus::ExpoReady { sdk_version, .. } = status {
            assert_eq!(sdk_version, "unknown");
        }
    }
}
