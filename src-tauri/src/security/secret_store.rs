use anyhow::{Context, Result};
use keyring::{Entry, Error as KeyringError};

const SERVICE_NAME: &str = "axiom";

/// Secret store abstraction for secure storage of API keys and secrets
pub struct SecretStore;

impl SecretStore {
    /// Save a secret to the OS secure storage
    pub fn save(key: &str, value: &str) -> Result<()> {
        let entry = Entry::new(SERVICE_NAME, key)
            .map_err(|e| anyhow::anyhow!("Failed to create keyring entry: {}", e))?;
        
        entry.set_password(value)
            .map_err(|e| anyhow::anyhow!("Failed to save secret: {}", e))
    }

    /// Load a secret from the OS secure storage
    pub fn load(key: &str) -> Result<Option<String>> {
        let entry = match Entry::new(SERVICE_NAME, key) {
            Ok(entry) => entry,
            Err(KeyringError::NoEntry) => return Ok(None),
            Err(e) => return Err(anyhow::anyhow!("Failed to create keyring entry: {}", e)),
        };

        match entry.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(e) => Err(anyhow::anyhow!("Failed to load secret: {}", e)),
        }
    }

    /// Delete a secret from the OS secure storage
    pub fn delete(key: &str) -> Result<()> {
        let entry = match Entry::new(SERVICE_NAME, key) {
            Ok(entry) => entry,
            Err(KeyringError::NoEntry) => return Ok(()),
            Err(e) => return Err(anyhow::anyhow!("Failed to create keyring entry: {}", e)),
        };

        match entry.delete_credential() {
            Ok(_) => Ok(()),
            Err(KeyringError::NoEntry) => Ok(()),
            Err(e) => Err(anyhow::anyhow!("Failed to delete secret: {}", e)),
        }
    }

    /// Check if a secret exists in the OS secure storage
    pub fn exists(key: &str) -> bool {
        Self::load(key).map(|v| v.is_some()).unwrap_or(false)
    }
}

/// Helper for OpenAI API key secret management
pub mod openai {
    use super::*;
    const KEY_NAME: &str = "openai_api_key";

    pub fn save(key: &str) -> Result<()> {
        SecretStore::save(KEY_NAME, key)
    }

    pub fn load() -> Result<Option<String>> {
        SecretStore::load(KEY_NAME)
    }

    pub fn delete() -> Result<()> {
        SecretStore::delete(KEY_NAME)
    }

    pub fn exists() -> bool {
        SecretStore::exists(KEY_NAME)
    }
}

/// Helper for Anthropic API key secret management
pub mod anthropic {
    use super::*;
    const KEY_NAME: &str = "anthropic_api_key";

    pub fn save(key: &str) -> Result<()> {
        SecretStore::save(KEY_NAME, key)
    }

    pub fn load() -> Result<Option<String>> {
        SecretStore::load(KEY_NAME)
    }

    pub fn delete() -> Result<()> {
        SecretStore::delete(KEY_NAME)
    }

    pub fn exists() -> bool {
        SecretStore::exists(KEY_NAME)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secret_store_cycle() {
        let test_key = "test_key_secret_store";
        let test_value = "test_value_12345";

        // Test save
        let save_result = SecretStore::save(test_key, test_value);
        assert!(save_result.is_ok(), "Save should succeed");

        // Test load
        let load_result = SecretStore::load(test_key);
        assert!(load_result.is_ok(), "Load should succeed");
        assert_eq!(load_result.unwrap(), Some(test_value.to_string()));

        // Test exists
        assert!(SecretStore::exists(test_key), "Secret should exist");

        // Test delete
        let delete_result = SecretStore::delete(test_key);
        assert!(delete_result.is_ok(), "Delete should succeed");

        // Verify deleted
        assert!(!SecretStore::exists(test_key), "Secret should not exist after deletion");
    }
}
