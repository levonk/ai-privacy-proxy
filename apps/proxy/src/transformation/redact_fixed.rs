use crate::transformation::config::TransformationParams;

/// Redact text by replacing with a fixed number of characters
pub fn redact_fixed_length(_text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::RedactFixedLength { char, length } => {
            if char.is_empty() {
                return Err("Redaction character cannot be empty".to_string());
            }
            
            if *length == 0 {
                return Ok(String::new());
            }
            
            let redaction_char = char.chars().next().unwrap();
            let redacted: String = (0..*length).map(|_| redaction_char).collect();
            Ok(redacted)
        }
        _ => Err("Invalid parameters for fixed-length redaction".to_string()),
    }
}

/// Redact text by replacing with a fixed number of characters, ensuring minimum byte length
pub fn redact_fixed_length_bytes(_text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::RedactFixedLength { char, length } => {
            if char.is_empty() {
                return Err("Redaction character cannot be empty".to_string());
            }
            
            if *length == 0 {
                return Ok(String::new());
            }
            
            let redaction_char = char.chars().next().unwrap();
            let char_byte_len = redaction_char.len_utf8();
            
            // Calculate how many characters we need to reach the target byte length
            let char_count = (*length + char_byte_len - 1) / char_byte_len;
            
            let redacted: String = (0..char_count).map(|_| redaction_char).collect();
            
            // Ensure we're at least as long as the target length
            if redacted.len() < *length {
                let padding = *length - redacted.len();
                let padding_str: String = (0..padding).map(|_| redaction_char).collect();
                Ok(format!("{}{}", redacted, padding_str))
            } else {
                Ok(redacted)
            }
        }
        _ => Err("Invalid parameters for fixed-length redaction".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_fixed_length_basic() {
        let params = TransformationParams::RedactFixedLength {
            char: "*".to_string(),
            length: 8,
        };
        
        let result = redact_fixed_length("hello", &params).unwrap();
        assert_eq!(result, "********");
        assert_eq!(result.len(), 8);
    }

    #[test]
    fn test_redact_fixed_length_longer_text() {
        let params = TransformationParams::RedactFixedLength {
            char: "*".to_string(),
            length: 5,
        };
        
        let result = redact_fixed_length("this is a very long text", &params).unwrap();
        assert_eq!(result, "*****");
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_redact_fixed_length_zero() {
        let params = TransformationParams::RedactFixedLength {
            char: "*".to_string(),
            length: 0,
        };
        
        let result = redact_fixed_length("hello", &params).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn test_redact_fixed_length_custom_char() {
        let params = TransformationParams::RedactFixedLength {
            char: "X".to_string(),
            length: 10,
        };
        
        let result = redact_fixed_length("test", &params).unwrap();
        assert_eq!(result, "XXXXXXXXXX");
    }

    #[test]
    fn test_redact_fixed_length_bytes() {
        let params = TransformationParams::RedactFixedLength {
            char: "*".to_string(),
            length: 10,
        };
        
        let result = redact_fixed_length_bytes("hello", &params).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_redact_fixed_length_bytes_unicode() {
        let params = TransformationParams::RedactFixedLength {
            char: "*".to_string(),
            length: 10,
        };
        
        let result = redact_fixed_length_bytes("héllo", &params).unwrap();
        assert_eq!(result.len(), 10);
    }

    #[test]
    fn test_redact_fixed_length_invalid_char() {
        let params = TransformationParams::RedactFixedLength {
            char: "".to_string(),
            length: 8,
        };
        
        let result = redact_fixed_length("hello", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_redact_fixed_length_wrong_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = redact_fixed_length("hello", &params);
        assert!(result.is_err());
    }
}
