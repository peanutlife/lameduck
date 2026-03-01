use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::crypto;

#[derive(Error, Debug)]
pub enum StoreError {
    #[error("Token not found for service: {0}")]
    NotFound(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Crypto error: {0}")]
    Crypto(#[from] crypto::CryptoError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredToken {
    pub service: String,
    pub provider: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub scopes: Vec<String>,
    pub created_at: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct VaultFile {
    version: String,
    tokens: HashMap<String, Vec<u8>>,
}

pub struct TokenStore {
    vault_path: PathBuf,
    master_key: [u8; 32],
}

impl TokenStore {
    pub fn new(vault_dir: &Path, master_key: [u8; 32]) -> Result<Self, StoreError> {
        std::fs::create_dir_all(vault_dir)?;
        Ok(Self {
            vault_path: vault_dir.join("vault.json"),
            master_key,
        })
    }

    pub fn store_token(&self, token: &StoredToken) -> Result<(), StoreError> {
        let mut vault = self.load_vault()?;
        let json = serde_json::to_vec(token)?;
        let encrypted = crypto::encrypt(&self.master_key, &json)?;
        vault.tokens.insert(token.service.clone(), encrypted);
        self.save_vault(&vault)?;
        Ok(())
    }

    pub fn get_token(&self, service: &str) -> Result<StoredToken, StoreError> {
        let vault = self.load_vault()?;
        let encrypted = vault
            .tokens
            .get(service)
            .ok_or_else(|| StoreError::NotFound(service.to_string()))?;
        let json = crypto::decrypt(&self.master_key, encrypted)?;
        let token: StoredToken = serde_json::from_slice(&json)?;
        Ok(token)
    }

    pub fn delete_token(&self, service: &str) -> Result<(), StoreError> {
        let mut vault = self.load_vault()?;
        vault.tokens.remove(service);
        self.save_vault(&vault)?;
        Ok(())
    }

    pub fn list_services(&self) -> Result<Vec<String>, StoreError> {
        let vault = self.load_vault()?;
        Ok(vault.tokens.keys().cloned().collect())
    }

    fn load_vault(&self) -> Result<VaultFile, StoreError> {
        if self.vault_path.exists() {
            let data = std::fs::read_to_string(&self.vault_path)?;
            Ok(serde_json::from_str(&data)?)
        } else {
            Ok(VaultFile {
                version: "1.0".to_string(),
                tokens: HashMap::new(),
            })
        }
    }

    fn save_vault(&self, vault: &VaultFile) -> Result<(), StoreError> {
        let json = serde_json::to_string_pretty(vault)?;
        std::fs::write(&self.vault_path, &json)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&self.vault_path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::keyring;
    use tempfile::TempDir;

    fn test_token(service: &str) -> StoredToken {
        StoredToken {
            service: service.to_string(),
            provider: "google".to_string(),
            access_token: "ya29.abc123".to_string(),
            refresh_token: Some("1//refresh_xyz".to_string()),
            scopes: vec!["gmail.readonly".to_string(), "gmail.send".to_string()],
            created_at: "2026-03-01T00:00:00Z".to_string(),
            expires_at: Some("2026-03-01T01:00:00Z".to_string()),
        }
    }

    #[test]
    fn store_and_retrieve_token() {
        let tmp = TempDir::new().unwrap();
        let key = keyring::generate_master_key();
        let store = TokenStore::new(tmp.path(), key).unwrap();

        let token = test_token("gmail");
        store.store_token(&token).unwrap();

        let retrieved = store.get_token("gmail").unwrap();
        assert_eq!(retrieved.access_token, "ya29.abc123");
        assert_eq!(retrieved.scopes.len(), 2);
        assert_eq!(retrieved.refresh_token, Some("1//refresh_xyz".to_string()));
    }

    #[test]
    fn list_services() {
        let tmp = TempDir::new().unwrap();
        let key = keyring::generate_master_key();
        let store = TokenStore::new(tmp.path(), key).unwrap();

        store.store_token(&test_token("gmail")).unwrap();
        store.store_token(&test_token("drive")).unwrap();

        let mut services = store.list_services().unwrap();
        services.sort();
        assert_eq!(services, vec!["drive", "gmail"]);
    }

    #[test]
    fn delete_token() {
        let tmp = TempDir::new().unwrap();
        let key = keyring::generate_master_key();
        let store = TokenStore::new(tmp.path(), key).unwrap();

        store.store_token(&test_token("gmail")).unwrap();
        store.delete_token("gmail").unwrap();
        assert!(store.get_token("gmail").is_err());
    }

    #[test]
    fn get_nonexistent_token_fails() {
        let tmp = TempDir::new().unwrap();
        let key = keyring::generate_master_key();
        let store = TokenStore::new(tmp.path(), key).unwrap();

        let result = store.get_token("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn wrong_key_cannot_read_vault() {
        let tmp = TempDir::new().unwrap();
        let key1 = keyring::generate_master_key();
        let key2 = keyring::generate_master_key();

        let store1 = TokenStore::new(tmp.path(), key1).unwrap();
        store1.store_token(&test_token("gmail")).unwrap();

        let store2 = TokenStore::new(tmp.path(), key2).unwrap();
        let result = store2.get_token("gmail");
        assert!(result.is_err());
    }

    #[test]
    #[cfg(unix)]
    fn vault_file_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = TempDir::new().unwrap();
        let key = keyring::generate_master_key();
        let store = TokenStore::new(tmp.path(), key).unwrap();

        store.store_token(&test_token("test")).unwrap();

        let perms = std::fs::metadata(tmp.path().join("vault.json"))
            .unwrap()
            .permissions();
        assert_eq!(perms.mode() & 0o777, 0o600);
    }

    #[test]
    fn overwrite_existing_token() {
        let tmp = TempDir::new().unwrap();
        let key = keyring::generate_master_key();
        let store = TokenStore::new(tmp.path(), key).unwrap();

        let mut token = test_token("gmail");
        store.store_token(&token).unwrap();

        token.access_token = "ya29.new_token".to_string();
        store.store_token(&token).unwrap();

        let retrieved = store.get_token("gmail").unwrap();
        assert_eq!(retrieved.access_token, "ya29.new_token");
    }
}
