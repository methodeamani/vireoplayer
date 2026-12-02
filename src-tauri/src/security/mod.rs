use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use rand::RngCore;

use crate::error::{AppError, AppResult};

const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 12;
const SECRET_PREFIX: &str = "v1:";

/// Charge la clé locale de chiffrement, ou la génère avec des permissions privées.
pub fn load_or_create_key(path: impl AsRef<Path>) -> AppResult<[u8; KEY_LENGTH]> {
    let path = path.as_ref();
    if path.exists() {
        let raw = std::fs::read_to_string(path)?;
        let decoded = hex::decode(raw.trim())
            .map_err(|_| AppError::Validation("clé locale d'identité invalide".to_string()))?;
        return decoded
            .try_into()
            .map_err(|_| AppError::Validation("clé locale d'identité invalide".to_string()));
    }

    let mut key = [0u8; KEY_LENGTH];
    rand::thread_rng().fill_bytes(&mut key);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(hex::encode(key).as_bytes())?;
    file.sync_all()?;
    Ok(key)
}

/// Chiffre un secret avec ChaCha20-Poly1305 et un nonce aléatoire.
pub fn encrypt_secret(key: &[u8; KEY_LENGTH], plaintext: &str) -> AppResult<String> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let mut nonce = [0u8; NONCE_LENGTH];
    rand::thread_rng().fill_bytes(&mut nonce);
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext.as_bytes())
        .map_err(|_| AppError::Validation("chiffrement d'identité impossible".to_string()))?;
    Ok(format!(
        "{SECRET_PREFIX}{}:{}",
        hex::encode(nonce),
        hex::encode(ciphertext)
    ))
}

/// Déchiffre un secret. Les anciennes valeurs Ed25519 en clair restent lisibles.
pub fn decrypt_secret(key: &[u8; KEY_LENGTH], stored: &str) -> AppResult<String> {
    let Some(payload) = stored.strip_prefix(SECRET_PREFIX) else {
        if stored.len() == 64 && stored.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(stored.to_string());
        }
        return Err(AppError::Validation(
            "clé privée d'identité illisible".to_string(),
        ));
    };
    let (nonce_hex, ciphertext_hex) = payload
        .split_once(':')
        .ok_or_else(|| AppError::Validation("clé privée d'identité illisible".to_string()))?;
    let nonce = hex::decode(nonce_hex)
        .map_err(|_| AppError::Validation("clé privée d'identité illisible".to_string()))?;
    let nonce: [u8; NONCE_LENGTH] = nonce
        .try_into()
        .map_err(|_| AppError::Validation("clé privée d'identité illisible".to_string()))?;
    let ciphertext = hex::decode(ciphertext_hex)
        .map_err(|_| AppError::Validation("clé privée d'identité illisible".to_string()))?;
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|_| AppError::Validation("clé privée d'identité illisible".to_string()))?;
    String::from_utf8(plaintext)
        .map_err(|_| AppError::Validation("clé privée d'identité illisible".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_and_decrypts_secret() {
        let key = [7u8; KEY_LENGTH];
        let encrypted = encrypt_secret(&key, "secret-value").unwrap();
        assert!(encrypted.starts_with(SECRET_PREFIX));
        assert_ne!(encrypted, "secret-value");
        assert_eq!(decrypt_secret(&key, &encrypted).unwrap(), "secret-value");
    }

    #[test]
    fn decrypts_legacy_plaintext_and_rejects_tampering() {
        let key = [9u8; KEY_LENGTH];
        let plaintext = "a".repeat(64);
        assert_eq!(decrypt_secret(&key, &plaintext).unwrap(), plaintext);

        let encrypted = encrypt_secret(&key, "secret-value").unwrap();
        let tampered = format!("{encrypted}00");
        assert!(decrypt_secret(&key, &tampered).is_err());
        assert!(decrypt_secret(&key, "pas-un-secret").is_err());
    }

    #[test]
    fn creates_private_key_file() {
        let path = std::env::temp_dir().join(format!(
            "vireoplayer-identity-key-{}-{}.key",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let key = load_or_create_key(&path).unwrap();
        assert_eq!(key.len(), KEY_LENGTH);
        let loaded = load_or_create_key(&path).unwrap();
        assert_eq!(key, loaded);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0);
        }
        std::fs::remove_file(path).ok();
    }
}
