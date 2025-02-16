use crate::error::AppError;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::Rng;
use std::sync::Arc;

pub struct EncryptionService {
    key: Arc<[u8; 32]>,
}

impl EncryptionService {
    pub fn new(key: &[u8]) -> Result<Self, AppError> {
        if key.len() != 32 {
            return Err(AppError::Validation(
                "Encryption key must be 32 bytes".into(),
            ));
        }
        let mut fixed_key = [0u8; 32];
        fixed_key.copy_from_slice(key);
        Ok(Self {
            key: Arc::new(fixed_key),
        })
    }

    pub fn encrypt(&self, plaintext: &str) -> Result<String, AppError> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AppError::Auth(format!("Failed to initialize cipher: {}", e)))?;

        let nonce = Nonce::from_slice(&rand::thread_rng().gen::<[u8; 12]>());

        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes().as_ref())
            .map_err(|e| AppError::Auth(format!("Encryption failed: {}", e)))?;

        let mut combined = nonce.to_vec();
        combined.extend(ciphertext);
        Ok(BASE64.encode(combined))
    }

    pub fn decrypt(&self, ciphertext: &str) -> Result<String, AppError> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| AppError::Auth(format!("Failed to initialize cipher: {}", e)))?;

        let decoded = BASE64
            .decode(ciphertext)
            .map_err(|e| AppError::Auth(format!("Invalid base64: {}", e)))?;

        if decoded.len() < 12 {
            return Err(AppError::Auth("Invalid encrypted data".into()));
        }

        let (nonce, encrypted) = decoded.split_at(12);
        let nonce = Nonce::from_slice(nonce);

        let plaintext = cipher
            .decrypt(nonce, encrypted)
            .map_err(|e| AppError::Auth(format!("Decryption failed: {}", e)))?;

        String::from_utf8(plaintext).map_err(|e| AppError::Auth(format!("Invalid UTF-8: {}", e)))
    }

    pub fn encrypt_wallet_key(&self, private_key: &str) -> Result<String, AppError> {
        self.encrypt(private_key)
    }

    pub fn decrypt_wallet_key(&self, encrypted_key: &str) -> Result<String, AppError> {
        self.decrypt(encrypted_key)
    }

    // Helper for encrypting sensitive data with additional context
    pub fn encrypt_sensitive(&self, data: &str, context: &str) -> Result<String, AppError> {
        let combined = format!("{}:{}", context, data);
        self.encrypt(&combined)
    }

    pub fn decrypt_sensitive(
        &self,
        encrypted: &str,
        expected_context: &str,
    ) -> Result<String, AppError> {
        let decrypted = self.decrypt(encrypted)?;
        let parts: Vec<&str> = decrypted.splitn(2, ':').collect();

        if parts.len() != 2 || parts[0] != expected_context {
            return Err(AppError::Auth("Invalid data context".into()));
        }

        Ok(parts[1].to_string())
    }
}
