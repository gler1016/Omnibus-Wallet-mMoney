use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::Rng;

pub fn encrypt(data: &str, key: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    let cipher = Aes256Gcm::new_from_slice(key)?;
    let nonce = Nonce::from_slice(&rand::thread_rng().gen::<[u8; 12]>());

    let ciphertext = cipher
        .encrypt(nonce, data.as_bytes().as_ref())
        .map_err(|e| format!("Encryption failed: {}", e))?;

    let mut combined = nonce.to_vec();
    combined.extend(ciphertext);
    Ok(BASE64.encode(combined))
}

pub fn decrypt(encrypted_data: &str, key: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    let cipher = Aes256Gcm::new_from_slice(key)?;
    let decoded = BASE64.decode(encrypted_data)?;

    if decoded.len() < 12 {
        return Err("Invalid encrypted data".into());
    }

    let (nonce, ciphertext) = decoded.split_at(12);
    let nonce = Nonce::from_slice(nonce);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;

    String::from_utf8(plaintext).map_err(|e| format!("Invalid UTF-8: {}", e).into())
}
