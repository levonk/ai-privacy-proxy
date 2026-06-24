use crate::transformation::config::TransformationParams;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::Rng;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Reversible hash substitution using encryption for analytics
pub fn reversible_hash_substitute(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::ReversibleHash {
            encryption_key,
            prefix,
        } => {
            let encrypted = encrypt_data(text, encryption_key)?;
            Ok(format!("{}{}", prefix, encrypted))
        }
        _ => Err("Invalid parameters for reversible hash substitution".to_string()),
    }
}

/// Reverse a reversible hash substitution
pub fn reversible_hash_reverse(
    encrypted_text: &str,
    params: &TransformationParams,
) -> Result<String, String> {
    match params {
        TransformationParams::ReversibleHash {
            encryption_key,
            prefix,
        } => {
            if !encrypted_text.starts_with(prefix) {
                return Err("Encrypted text does not have expected prefix".to_string());
            }
            
            let encrypted_part = &encrypted_text[prefix.len()..];
            let decrypted = decrypt_data(encrypted_part, encryption_key)?;
            Ok(decrypted)
        }
        _ => Err("Invalid parameters for reversible hash substitution".to_string()),
    }
}

/// Encrypt data using AES-256-GCM
fn encrypt_data(plaintext: &str, key: &str) -> Result<String, String> {
    // Derive a 256-bit key from the provided key
    let key_bytes = derive_key(key);
    
    // Generate a random nonce
    let mut nonce_bytes = [0u8; 12];
    let mut rng = rand::thread_rng();
    rng.fill(&mut nonce_bytes);
    let nonce = Nonce::from(nonce_bytes);
    
    // Create cipher
    let cipher = Aes256Gcm::new((&key_bytes).into());
    
    // Encrypt
    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {}", e))?;
    
    // Combine nonce and ciphertext for storage
    let mut combined = nonce_bytes.to_vec();
    combined.extend_from_slice(&ciphertext);
    
    // Encode as base64
    Ok(BASE64.encode(&combined))
}

/// Decrypt data using AES-256-GCM
fn decrypt_data(encrypted_b64: &str, key: &str) -> Result<String, String> {
    // Derive the key
    let key_bytes = derive_key(key);
    
    // Decode base64
    let combined = BASE64
        .decode(encrypted_b64)
        .map_err(|e| format!("Base64 decode failed: {}", e))?;
    
    if combined.len() < 12 {
        return Err("Invalid encrypted data: too short".to_string());
    }
    
    // Split nonce and ciphertext
    let (nonce_bytes, ciphertext) = combined.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);
    
    // Create cipher
    let cipher = Aes256Gcm::new((&key_bytes).into());
    
    // Decrypt
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;
    
    String::from_utf8(plaintext).map_err(|e| format!("Invalid UTF-8: {}", e))
}

/// Derive a 256-bit key from a string using SHA-256
fn derive_key(key: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    let result = hasher.finalize();
    let mut key_bytes = [0u8; 32];
    key_bytes.copy_from_slice(&result[..32]);
    key_bytes
}

/// Context for managing reversible hash operations
pub struct ReversibleHashContext {
    cache: HashMap<String, String>,
    encryption_key: String,
    prefix: String,
}

impl ReversibleHashContext {
    pub fn new(encryption_key: String, prefix: String) -> Self {
        Self {
            cache: HashMap::new(),
            encryption_key,
            prefix,
        }
    }

    /// Encrypt a value and cache it
    pub fn encrypt(&mut self, plaintext: &str) -> Result<String, String> {
        let params = TransformationParams::ReversibleHash {
            encryption_key: self.encryption_key.clone(),
            prefix: self.prefix.clone(),
        };
        
        let encrypted = reversible_hash_substitute(plaintext, &params)?;
        self.cache.insert(plaintext.to_string(), encrypted.clone());
        Ok(encrypted)
    }

    /// Decrypt a value (with cache lookup)
    pub fn decrypt(&self, encrypted: &str) -> Result<String, String> {
        // First try to find in cache by value
        for (plain, enc) in &self.cache {
            if enc == encrypted {
                return Ok(plain.clone());
            }
        }
        
        // If not in cache, decrypt directly
        let params = TransformationParams::ReversibleHash {
            encryption_key: self.encryption_key.clone(),
            prefix: self.prefix.clone(),
        };
        
        reversible_hash_reverse(encrypted, &params)
    }

    /// Batch encrypt multiple values
    pub fn encrypt_batch(&mut self, values: &[String]) -> Result<Vec<String>, String> {
        values
            .iter()
            .map(|v| self.encrypt(v))
            .collect()
    }

    /// Batch decrypt multiple values
    pub fn decrypt_batch(&self, encrypted_values: &[String]) -> Result<Vec<String>, String> {
        encrypted_values
            .iter()
            .map(|v| self.decrypt(v))
            .collect()
    }

    /// Clear the cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Get cache size
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }
}

/// Generate a secure encryption key
pub fn generate_encryption_key() -> String {
    let mut key_bytes = [0u8; 32];
    let mut rng = rand::thread_rng();
    rng.fill(&mut key_bytes);
    BASE64.encode(&key_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reversible_hash_substitute() {
        let params = TransformationParams::ReversibleHash {
            encryption_key: "test_key_123".to_string(),
            prefix: "ENC_".to_string(),
        };
        
        let result = reversible_hash_substitute("hello world", &params).unwrap();
        assert!(result.starts_with("ENC_"));
        assert!(result.len() > 4);
    }

    #[test]
    fn test_reversible_hash_reverse() {
        let params = TransformationParams::ReversibleHash {
            encryption_key: "test_key_123".to_string(),
            prefix: "ENC_".to_string(),
        };
        
        let original = "hello world";
        let encrypted = reversible_hash_substitute(original, &params).unwrap();
        let decrypted = reversible_hash_reverse(&encrypted, &params).unwrap();
        
        assert_eq!(original, decrypted);
    }

    #[test]
    fn test_reversible_hash_wrong_prefix() {
        let params = TransformationParams::ReversibleHash {
            encryption_key: "test_key_123".to_string(),
            prefix: "ENC_".to_string(),
        };
        
        let result = reversible_hash_reverse("WRONG_PREFIX_data", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_reversible_hash_wrong_key() {
        let encrypt_params = TransformationParams::ReversibleHash {
            encryption_key: "key1".to_string(),
            prefix: "ENC_".to_string(),
        };
        
        let decrypt_params = TransformationParams::ReversibleHash {
            encryption_key: "key2".to_string(),
            prefix: "ENC_".to_string(),
        };
        
        let encrypted = reversible_hash_substitute("hello", &encrypt_params).unwrap();
        let result = reversible_hash_reverse(&encrypted, &decrypt_params);
        assert!(result.is_err());
    }

    #[test]
    fn test_reversible_hash_context() {
        let mut context = ReversibleHashContext::new(
            "test_key".to_string(),
            "ENC_".to_string(),
        );
        
        let encrypted = context.encrypt("test_value").unwrap();
        assert!(encrypted.starts_with("ENC_"));
        
        let decrypted = context.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, "test_value");
    }

    #[test]
    fn test_reversible_hash_context_cache() {
        let mut context = ReversibleHashContext::new(
            "test_key".to_string(),
            "ENC_".to_string(),
        );
        
        context.encrypt("value1").unwrap();
        context.encrypt("value2").unwrap();
        
        assert_eq!(context.cache_size(), 2);
        
        context.clear_cache();
        assert_eq!(context.cache_size(), 0);
    }

    #[test]
    fn test_reversible_hash_batch() {
        let mut context = ReversibleHashContext::new(
            "test_key".to_string(),
            "ENC_".to_string(),
        );
        
        let values = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let encrypted = context.encrypt_batch(&values).unwrap();
        assert_eq!(encrypted.len(), 3);
        
        let decrypted = context.decrypt_batch(&encrypted).unwrap();
        assert_eq!(decrypted, values);
    }

    #[test]
    fn test_generate_encryption_key() {
        let key1 = generate_encryption_key();
        let key2 = generate_encryption_key();
        
        assert_ne!(key1, key2);
        assert!(key1.len() > 20);
    }

    #[test]
    fn test_reversible_hash_invalid_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = reversible_hash_substitute("test", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let params = TransformationParams::ReversibleHash {
            encryption_key: "secure_key_456".to_string(),
            prefix: "SEC_".to_string(),
        };
        
        let test_cases = vec![
            "simple text",
            "email@example.com",
            "123-45-6789",
            "Hello, World! 123",
            "特殊字符テスト",
        ];
        
        for original in test_cases {
            let encrypted = reversible_hash_substitute(original, &params).unwrap();
            let decrypted = reversible_hash_reverse(&encrypted, &params).unwrap();
            assert_eq!(original, decrypted, "Failed for: {}", original);
        }
    }
}
