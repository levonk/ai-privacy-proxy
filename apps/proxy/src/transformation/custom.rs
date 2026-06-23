use crate::transformation::config::TransformationParams;
use regex::Regex;

/// Apply custom regex pattern replacement to text
pub fn custom_pattern_replace(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::CustomPattern { pattern, replacement } => {
            // Compile the regex pattern
            let regex = Regex::new(pattern)
                .map_err(|e| format!("Invalid regex pattern: {}", e))?;
            
            // Apply the replacement
            let result = regex.replace_all(text, replacement).to_string();
            Ok(result)
        }
        _ => Err("Invalid parameters for custom pattern replacement".to_string()),
    }
}

/// Apply custom regex pattern replacement with a limit on number of replacements
pub fn custom_pattern_replace_limit(text: &str, params: &TransformationParams, limit: usize) -> Result<String, String> {
    match params {
        TransformationParams::CustomPattern { pattern, replacement } => {
            let regex = Regex::new(pattern)
                .map_err(|e| format!("Invalid regex pattern: {}", e))?;
            
            let mut result = String::new();
            let mut count = 0;
            let mut last_end = 0;
            
            // Apply replacement with limit by rebuilding the string
            for mat in regex.find_iter(text) {
                if count >= limit {
                    break;
                }
                
                // Add the text before the match
                result.push_str(&text[last_end..mat.start()]);
                // Add the replacement
                result.push_str(replacement);
                
                last_end = mat.end();
                count += 1;
            }
            
            // Add the remaining text
            result.push_str(&text[last_end..]);
            
            Ok(result)
        }
        _ => Err("Invalid parameters for custom pattern replacement".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_pattern_replace_basic() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\d{3}-\d{2}-\d{4}".to_string(),
            replacement: "***-**-****".to_string(),
        };
        
        let result = custom_pattern_replace("SSN: 123-45-6789", &params).unwrap();
        assert_eq!(result, "SSN: ***-**-****");
    }

    #[test]
    fn test_custom_pattern_replace_email() {
        let params = TransformationParams::CustomPattern {
            pattern: r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}".to_string(),
            replacement: "[REDACTED]".to_string(),
        };
        
        let result = custom_pattern_replace("Contact: test@example.com", &params).unwrap();
        assert_eq!(result, "Contact: [REDACTED]");
    }

    #[test]
    fn test_custom_pattern_replace_multiple() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\d+".to_string(),
            replacement: "[NUM]".to_string(),
        };
        
        let result = custom_pattern_replace("Call 123-456-7890 or 987-654-3210", &params).unwrap();
        assert_eq!(result, "Call [NUM]-[NUM]-[NUM] or [NUM]-[NUM]-[NUM]");
    }

    #[test]
    fn test_custom_pattern_replace_no_match() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\d{3}-\d{2}-\d{4}".to_string(),
            replacement: "***-**-****".to_string(),
        };
        
        let result = custom_pattern_replace("No SSN here", &params).unwrap();
        assert_eq!(result, "No SSN here");
    }

    #[test]
    fn test_custom_pattern_replace_groups() {
        let params = TransformationParams::CustomPattern {
            pattern: r"(\d{3})-(\d{2})-(\d{4})".to_string(),
            replacement: "$1-**-$3".to_string(),
        };
        
        let result = custom_pattern_replace("SSN: 123-45-6789", &params).unwrap();
        assert_eq!(result, "SSN: 123-**-6789");
    }

    #[test]
    fn test_custom_pattern_replace_invalid_regex() {
        let params = TransformationParams::CustomPattern {
            pattern: r"[invalid(".to_string(),
            replacement: "X".to_string(),
        };
        
        let result = custom_pattern_replace("test", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_custom_pattern_replace_wrong_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = custom_pattern_replace("test", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_custom_pattern_replace_limit() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\d+".to_string(),
            replacement: "[NUM]".to_string(),
        };
        
        let result = custom_pattern_replace_limit("123 456 789", &params, 2).unwrap();
        assert_eq!(result, "[NUM] [NUM] 789");
    }

    #[test]
    fn test_custom_pattern_replace_limit_zero() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\d+".to_string(),
            replacement: "[NUM]".to_string(),
        };
        
        let result = custom_pattern_replace_limit("123 456 789", &params, 0).unwrap();
        assert_eq!(result, "123 456 789");
    }

    #[test]
    fn test_custom_pattern_replace_phone() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\(\d{3}\)\s*\d{3}-\d{4}".to_string(),
            replacement: "[PHONE]".to_string(),
        };
        
        let result = custom_pattern_replace("Call (555) 123-4567", &params).unwrap();
        assert_eq!(result, "Call [PHONE]");
    }

    #[test]
    fn test_custom_pattern_replace_credit_card() {
        let params = TransformationParams::CustomPattern {
            pattern: r"\d{4}-\d{4}-\d{4}-\d{4}".to_string(),
            replacement: "****-****-****-****".to_string(),
        };
        
        let result = custom_pattern_replace("Card: 1234-5678-9012-3456", &params).unwrap();
        assert_eq!(result, "Card: ****-****-****-****");
    }
}
