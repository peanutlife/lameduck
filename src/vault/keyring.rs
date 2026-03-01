use rand::RngCore;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum KeyringError {
    #[error("Key derivation failed: {0}")]
    DerivationFailed(String),
}

/// Derive a 32-byte encryption key from a passphrase using Argon2id.
pub fn derive_key(passphrase: &str, salt: &[u8]) -> Result<[u8; 32], KeyringError> {
    let params = argon2::Params::new(65536, 3, 4, Some(32))
        .map_err(|e| KeyringError::DerivationFailed(e.to_string()))?;

    let argon2 = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

    let mut key = [0u8; 32];
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|e| KeyringError::DerivationFailed(e.to_string()))?;

    Ok(key)
}

/// Generate a random 16-byte salt.
pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}

/// Generate a random 32-byte master key.
pub fn generate_master_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut key);
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_key_deterministic() {
        let salt = generate_salt();
        let key1 = derive_key("my_passphrase", &salt).unwrap();
        let key2 = derive_key("my_passphrase", &salt).unwrap();
        assert_eq!(key1, key2);
    }

    #[test]
    fn different_passphrase_different_key() {
        let salt = generate_salt();
        let key1 = derive_key("passphrase_one", &salt).unwrap();
        let key2 = derive_key("passphrase_two", &salt).unwrap();
        assert_ne!(key1, key2);
    }

    #[test]
    fn different_salt_different_key() {
        let salt1 = generate_salt();
        let salt2 = generate_salt();
        let key1 = derive_key("same_passphrase", &salt1).unwrap();
        let key2 = derive_key("same_passphrase", &salt2).unwrap();
        assert_ne!(key1, key2);
    }

    #[test]
    fn master_key_is_32_bytes() {
        let key = generate_master_key();
        assert_eq!(key.len(), 32);
    }

    #[test]
    fn salt_is_16_bytes() {
        let salt = generate_salt();
        assert_eq!(salt.len(), 16);
    }

    #[test]
    fn generated_keys_are_unique() {
        let key1 = generate_master_key();
        let key2 = generate_master_key();
        assert_ne!(key1, key2);
    }
}
