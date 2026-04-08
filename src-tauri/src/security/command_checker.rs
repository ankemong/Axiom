/// Check if a command is potentially dangerous
pub fn is_dangerous_command(command: &str) -> bool {
    let command = command.trim().to_lowercase();

    // Destructive operations
    let dangerous_patterns = [
        "rm -rf",
        "rm -r",
        "rm -f",
        "del /f",
        "rmdir /s",
        "format",
        "mkfs",
        "dd if=",
        "sudo",
        "su -",
        "chmod 777",
        "chown",
        "shutdown",
        "reboot",
        "poweroff",
    ];

    dangerous_patterns.iter().any(|pattern| command.contains(pattern))
}

/// Get a human-readable risk description
pub fn get_risk_description(command: &str) -> Option<String> {
    if command.contains("rm") {
        return Some("This command will delete files. This action cannot be undone.".to_string());
    }
    if command.contains("sudo") || command.contains("su ") {
        return Some("This command requires elevated privileges.".to_string());
    }
    if command.contains("format") || command.contains("mkfs") {
        return Some("This command will format a disk. This will destroy all data.".to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dangerous_command_detection() {
        assert!(is_dangerous_command("rm -rf /tmp/test"));
        assert!(is_dangerous_command("sudo apt update"));
        assert!(!is_dangerous_command("ls -la"));
        assert!(!is_dangerous_command("cat README.md"));
    }
}
