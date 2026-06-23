use crate::transformation::config::TransformationParams;

/// Redact text by replacing characters with a fixed character, preserving original length
pub fn redact_same_length(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::RedactSameLength { char } => {
            if char.is_empty() {
                return Err("Redaction character cannot be empty".to_string());
            }
            
            let redaction_char = char.chars().next().unwrap();
            let redacted: String = text.chars().map(|_| redaction_char).collect();
            Ok(redacted)
        }
        _ => Err("Invalid parameters for same-length redaction".to_string()),
    }
}

/// Redact text by replacing characters with a fixed character, preserving original byte length
pub fn redact_same_length_bytes(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::RedactSameLength { char } => {
            if char.is_empty() {
                return Err("Redaction character cannot be empty".to_string());
            }
            
            let redaction_char = char.chars().next().unwrap();
            let byte_len = text.len();
            let char_byte_len = redaction_char.len_utf8();
            
            // Calculate how many characters we need
            let char_count = (byte_len + char_byte_len - 1) / char_byte_len;
            
            let redacted: String = (0..char_count).map(|_| redaction_char).collect();
            
            // Ensure we're at least as long as the original
            if redacted.len() < byte_len {
                // Pad with the redaction character
                let padding = byte_len - redacted.len();
                let padding_str: String = (0..padding).map(|_| redaction_char).collect();
                Ok(format!("{}{}", redacted, padding_str))
            } else {
                Ok(redacted)
            }
        }
        _ => Err("Invalid parameters for same-length redaction".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_same_length_basic() {
        let params = TransformationParams::RedactSameLength {
            char: "*".to_string(),
        };
        
        let result = redact_same_length("hello", &params).unwrap();
        assert_eq!(result, "*****");
        assert_eq!(result.len(), "hello".len());
    }

    #[test]
    fn test_redact_same_length_empty() {
        let params = TransformationParams::RedactSameLength {
            char: "*".to_string(),
        };
        
        let result = redact_same_length("", &params).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn test_redact_same_length_custom_char() {
        let params = TransformationParams::RedactSameLength {
            char: "X".to_string(),
        };
        
        let result = redact_same_length("test", &params).unwrap();
        assert_eq!(result, "XXXX");
    }

    #[test]
    fn test_redact_same_length_unicode() {
        let params = TransformationParams::RedactSameLength {
            char: "*".to_string(),
        };
        
        let result = redact_same_length("héllo wörld", &params).unwrap();
        assert_eq!(result.chars().count(), "héllo wörld".chars().count());
    }

    #[test]
    fn test_redact_same_length_bytes() {
        let params = TransformationParams::RedactSameLength {
            char: "*".to_string(),
        };
        
        let result = redact_same_length_bytes("hello", &params).unwrap();
        assert_eq!(result.len(), "hello".len());
    }

    #[test]
    fn test_redact_same_length_bytes_unicode() {
        let params = TransformationParams::RedactSameLength {
            char: "*".to_string(),
        };
        
        let result = redact_same_length_bytes("héllo", &params).unwrap();
        // UTF-8: h(1) + é(2) + l(1) + l(1) + o(1) = 6 bytes
        assert_eq!(result.len(), 6);
    }

    #[test]
    fn test_redact_same_length_invalid_char() {
        let params = TransformationParams::RedactSameLength {
            char: "".to_string(),
        };
        
        let result = redact_same_length("hello", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_redact_same_length_wrong_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = redact_same_length("hello", &params);
        assert!(result.is_err());
    }
}
