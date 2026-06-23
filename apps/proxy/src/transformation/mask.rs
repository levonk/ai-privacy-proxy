use crate::transformation::config::TransformationParams;

/// Mask text by showing first and last characters, masking the middle
pub fn mask_first_last(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::MaskFirstLast { first, last, mask_char } => {
            if mask_char.is_empty() {
                return Err("Mask character cannot be empty".to_string());
            }
            
            let chars: Vec<char> = text.chars().collect();
            let total_chars = chars.len();
            
            if total_chars == 0 {
                return Ok(String::new());
            }
            
            // If the text is shorter than first + last, show as much as possible
            let show_first = (*first).min(total_chars);
            let show_last = (*last).min(total_chars.saturating_sub(show_first));
            
            let mask_character = mask_char.chars().next().unwrap();
            
            if show_first + show_last >= total_chars {
                // If we're showing everything or more, just return the original
                return Ok(text.to_string());
            }
            
            let first_part: String = chars[..show_first].iter().collect();
            let last_part: String = chars[total_chars - show_last..].iter().collect();
            let mask_length = total_chars - show_first - show_last;
            let masked: String = (0..mask_length).map(|_| mask_character).collect();
            
            Ok(format!("{}{}{}", first_part, masked, last_part))
        }
        _ => Err("Invalid parameters for first/last masking".to_string()),
    }
}

/// Mask text by showing first and last characters, masking the middle (byte-aware)
pub fn mask_first_last_bytes(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::MaskFirstLast { first, last, mask_char } => {
            if mask_char.is_empty() {
                return Err("Mask character cannot be empty".to_string());
            }
            
            let total_bytes = text.len();
            
            if total_bytes == 0 {
                return Ok(String::new());
            }
            
            // For byte-based masking, we need to be careful with UTF-8
            // We'll try to show the first N characters and last M characters
            let chars: Vec<char> = text.chars().collect();
            let total_chars = chars.len();
            
            let show_first = (*first).min(total_chars);
            let show_last = (*last).min(total_chars.saturating_sub(show_first));
            
            let mask_character = mask_char.chars().next().unwrap();
            
            if show_first + show_last >= total_chars {
                return Ok(text.to_string());
            }
            
            let first_part: String = chars[..show_first].iter().collect();
            let last_part: String = chars[total_chars - show_last..].iter().collect();
            let mask_length = total_chars - show_first - show_last;
            let masked: String = (0..mask_length).map(|_| mask_character).collect();
            
            Ok(format!("{}{}{}", first_part, masked, last_part))
        }
        _ => Err("Invalid parameters for first/last masking".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_first_last_basic() {
        let params = TransformationParams::MaskFirstLast {
            first: 2,
            last: 2,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("hello", &params).unwrap();
        assert_eq!(result, "he*lo");
    }

    #[test]
    fn test_mask_first_last_longer() {
        let params = TransformationParams::MaskFirstLast {
            first: 3,
            last: 4,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("1234567890", &params).unwrap();
        assert_eq!(result, "123***7890");
    }

    #[test]
    fn test_mask_first_last_short_text() {
        let params = TransformationParams::MaskFirstLast {
            first: 2,
            last: 2,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("hi", &params).unwrap();
        // Text is shorter than first + last, so return original
        assert_eq!(result, "hi");
    }

    #[test]
    fn test_mask_first_last_empty() {
        let params = TransformationParams::MaskFirstLast {
            first: 2,
            last: 2,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("", &params).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn test_mask_first_last_custom_mask() {
        let params = TransformationParams::MaskFirstLast {
            first: 1,
            last: 1,
            mask_char: "X".to_string(),
        };
        
        let result = mask_first_last("hello", &params).unwrap();
        assert_eq!(result, "hXXXo");
    }

    #[test]
    fn test_mask_first_last_zero_first() {
        let params = TransformationParams::MaskFirstLast {
            first: 0,
            last: 2,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("hello", &params).unwrap();
        assert_eq!(result, "***lo");
    }

    #[test]
    fn test_mask_first_last_zero_last() {
        let params = TransformationParams::MaskFirstLast {
            first: 2,
            last: 0,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("hello", &params).unwrap();
        assert_eq!(result, "he***");
    }

    #[test]
    fn test_mask_first_last_unicode() {
        let params = TransformationParams::MaskFirstLast {
            first: 1,
            last: 1,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last("héllo", &params).unwrap();
        assert_eq!(result, "h***o");
    }

    #[test]
    fn test_mask_first_last_invalid_char() {
        let params = TransformationParams::MaskFirstLast {
            first: 2,
            last: 2,
            mask_char: "".to_string(),
        };
        
        let result = mask_first_last("hello", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_mask_first_last_wrong_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = mask_first_last("hello", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_mask_first_last_bytes() {
        let params = TransformationParams::MaskFirstLast {
            first: 2,
            last: 2,
            mask_char: "*".to_string(),
        };
        
        let result = mask_first_last_bytes("hello", &params).unwrap();
        assert_eq!(result, "he*lo");
    }
}
