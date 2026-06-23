use crate::transformation::config::TransformationParams;
use sha2::{Digest, Sha256};
use md5;

/// Generate a hash-based placeholder for the given text
pub fn hash_substitute(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::HashSubstitution { algorithm, prefix } => {
            let hash = match algorithm.to_lowercase().as_str() {
                "sha256" => {
                    let mut hasher = Sha256::new();
                    hasher.update(text.as_bytes());
                    format!("{:x}", hasher.finalize())
                }
                "md5" => {
                    let digest = md5::compute(text.as_bytes());
                    format!("{:x}", digest)
                }
                _ => {
                    return Err(format!("Unsupported hash algorithm: {}", algorithm));
                }
            };
            
            // Truncate hash to reasonable length and add prefix
            let truncated_hash = &hash[..hash.len().min(16)];
            Ok(format!("{}{}", prefix, truncated_hash))
        }
        _ => Err("Invalid parameters for hash substitution".to_string()),
    }
}

/// Generate a hash-based placeholder with a specific length
pub fn hash_substitute_with_length(text: &str, params: &TransformationParams, length: usize) -> Result<String, String> {
    let hash = hash_substitute(text, params)?;
    
    // Ensure the hash is at least the requested length
    if hash.len() < length {
        // Pad with zeros if hash is too short
        let padded = format!("{:0<width$}", hash, width = length);
        Ok(padded)
    } else {
        Ok(hash[..length].to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_substitute_sha256() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "sha256".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result = hash_substitute("test@example.com", &params).unwrap();
        assert!(result.starts_with("HASH_"));
        assert!(result.len() > "HASH_".len());
    }

    #[test]
    fn test_hash_substitute_md5() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "md5".to_string(),
            prefix: "H_".to_string(),
        };
        
        let result = hash_substitute("test@example.com", &params).unwrap();
        assert!(result.starts_with("H_"));
        assert!(result.len() > "H_".len());
    }

    #[test]
    fn test_hash_substitute_deterministic() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "sha256".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result1 = hash_substitute("test@example.com", &params).unwrap();
        let result2 = hash_substitute("test@example.com", &params).unwrap();
        assert_eq!(result1, result2);
    }

    #[test]
    fn test_hash_substitute_different_inputs() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "sha256".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result1 = hash_substitute("test@example.com", &params).unwrap();
        let result2 = hash_substitute("different@example.com", &params).unwrap();
        assert_ne!(result1, result2);
    }

    #[test]
    fn test_hash_substitute_invalid_algorithm() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "invalid".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result = hash_substitute("test@example.com", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_hash_substitute_with_length() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "sha256".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result = hash_substitute_with_length("test@example.com", &params, 32).unwrap();
        assert_eq!(result.len(), 32);
    }

    #[test]
    fn test_hash_substitute_with_length_padding() {
        let params = TransformationParams::HashSubstitution {
            algorithm: "md5".to_string(),
            prefix: "H_".to_string(),
        };
        
        // Request a length longer than the hash
        let result = hash_substitute_with_length("test@example.com", &params, 50).unwrap();
        assert_eq!(result.len(), 50);
    }
}
