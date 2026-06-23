use crate::detection::entity::PIIEntity;
use crate::transformation::config::{TransformationConfig, TransformationParams};
use crate::transformation::modes::TransformationMode;

/// Validation result for a transformation
#[derive(Debug, Clone, PartialEq)]
pub enum ValidationResult {
    /// Transformation is valid
    Valid,
    /// Transformation is invalid with reason
    Invalid(String),
}

/// Transformation validator
pub struct TransformationValidator {
    config: TransformationConfig,
}

impl TransformationValidator {
    /// Create a new validator with the given configuration
    pub fn new(config: TransformationConfig) -> Self {
        Self { config }
    }
    
    /// Create a validator with default configuration
    pub fn with_default_config() -> Self {
        Self::new(TransformationConfig::default())
    }
    
    /// Validate a transformation for a specific entity
    pub fn validate_transformation(&self, entity: &PIIEntity, original_text: &str, transformed_text: &str) -> ValidationResult {
        // Check that the transformed text is not empty when original is not
        if !original_text.is_empty() && transformed_text.is_empty() {
            return ValidationResult::Invalid("Transformation resulted in empty text".to_string());
        }
        
        // Check that the transformation doesn't significantly increase length (potential DoS)
        if transformed_text.len() > original_text.len() * 10 {
            return ValidationResult::Invalid("Transformation increased text length by more than 10x".to_string());
        }
        
        // Validate UTF-8 integrity
        if !std::str::from_utf8(transformed_text.as_bytes()).is_ok() {
            return ValidationResult::Invalid("Transformation resulted in invalid UTF-8".to_string());
        }
        
        // Check for transformation mode-specific validations
        let mode = self.config.get_mode(&entity.pii_type);
        self.validate_mode_specific(mode, original_text, transformed_text)
    }
    
    /// Validate mode-specific transformation rules
    fn validate_mode_specific(&self, mode: TransformationMode, original: &str, transformed: &str) -> ValidationResult {
        match mode {
            TransformationMode::LeaveAlone => {
                if original != transformed {
                    return ValidationResult::Invalid("LeaveAlone mode should not change text".to_string());
                }
            }
            TransformationMode::RedactSameLength => {
                if original.len() != transformed.len() {
                    return ValidationResult::Invalid("RedactSameLength should preserve length".to_string());
                }
            }
            TransformationMode::RedactFixedLength => {
                // Fixed length can be any length, but should be reasonable
                if transformed.len() > 100 {
                    return ValidationResult::Invalid("RedactFixedLength result is too long".to_string());
                }
            }
            TransformationMode::MaskFirstLast => {
                // Should preserve some structure
                if transformed.len() < 2 {
                    return ValidationResult::Invalid("MaskFirstLast result is too short".to_string());
                }
            }
            TransformationMode::HashSubstitution => {
                // Hash should be deterministic and not contain original text
                if transformed.contains(original) {
                    return ValidationResult::Invalid("Hash substitution should not contain original text".to_string());
                }
            }
            TransformationMode::DatePerturbation => {
                // Date perturbation should preserve format structure
                if !self.looks_like_date(transformed) {
                    return ValidationResult::Invalid("Date perturbation should result in valid date format".to_string());
                }
            }
            TransformationMode::CustomPattern => {
                // Custom patterns are harder to validate, just check basic sanity
                if transformed.len() > original.len() * 5 {
                    return ValidationResult::Invalid("Custom pattern replacement increased length too much".to_string());
                }
            }
        }
        
        ValidationResult::Valid
    }
    
    /// Check if text looks like a date
    fn looks_like_date(&self, text: &str) -> bool {
        // Basic heuristics for date-like strings
        let date_patterns = vec![
            r"\d{4}-\d{2}-\d{2}",     // ISO: 2024-06-15
            r"\d{2}/\d{2}/\d{4}",     // US: 06/15/2024
            r"\d{2}/\d{2}/\d{4}",     // European: 15/06/2024
            r"\d{4}/\d{2}/\d{2}",     // Alternative: 2024/06/15
        ];
        
        for pattern in date_patterns {
            if regex::Regex::new(pattern).map(|re| re.is_match(text)).unwrap_or(false) {
                return true;
            }
        }
        
        false
    }
    
    /// Validate that a transformation is reversible (for modes that support it)
    pub fn validate_reversibility(&self, mode: TransformationMode, original: &str, transformed: &str) -> ValidationResult {
        match mode {
            TransformationMode::HashSubstitution => {
                // Hash is not reversible without the original
                ValidationResult::Invalid("Hash substitution is not reversible".to_string())
            }
            TransformationMode::RedactSameLength | TransformationMode::RedactFixedLength | TransformationMode::MaskFirstLast => {
                // Redaction is not reversible
                ValidationResult::Invalid("Redaction/masking is not reversible".to_string())
            }
            TransformationMode::DatePerturbation => {
                // Date perturbation is not reversible without the seed
                ValidationResult::Invalid("Date perturbation is not reversible".to_string())
            }
            TransformationMode::LeaveAlone => {
                // LeaveAlone is trivially reversible
                if original == transformed {
                    ValidationResult::Valid
                } else {
                    ValidationResult::Invalid("LeaveAlone should preserve original".to_string())
                }
            }
            TransformationMode::CustomPattern => {
                // Custom patterns may or may not be reversible depending on the pattern
                // We can't determine this without analyzing the pattern
                ValidationResult::Valid
            }
        }
    }
    
    /// Validate transformation parameters
    pub fn validate_params(&self, params: &TransformationParams) -> ValidationResult {
        match params {
            TransformationParams::LeaveAlone => ValidationResult::Valid,
            TransformationParams::HashSubstitution { algorithm, prefix } => {
                if algorithm.is_empty() {
                    return ValidationResult::Invalid("Hash algorithm cannot be empty".to_string());
                }
                if prefix.len() > 50 {
                    return ValidationResult::Invalid("Hash prefix is too long".to_string());
                }
                ValidationResult::Valid
            }
            TransformationParams::RedactSameLength { char } => {
                if char.is_empty() {
                    return ValidationResult::Invalid("Redaction character cannot be empty".to_string());
                }
                if char.len() > 10 {
                    return ValidationResult::Invalid("Redaction character is too long".to_string());
                }
                ValidationResult::Valid
            }
            TransformationParams::RedactFixedLength { char, length } => {
                if char.is_empty() {
                    return ValidationResult::Invalid("Redaction character cannot be empty".to_string());
                }
                if *length > 100 {
                    return ValidationResult::Invalid("Fixed length is too long".to_string());
                }
                ValidationResult::Valid
            }
            TransformationParams::MaskFirstLast { first, last, mask_char } => {
                if mask_char.is_empty() {
                    return ValidationResult::Invalid("Mask character cannot be empty".to_string());
                }
                if *first > 20 {
                    return ValidationResult::Invalid("First character count is too large".to_string());
                }
                if *last > 20 {
                    return ValidationResult::Invalid("Last character count is too large".to_string());
                }
                ValidationResult::Valid
            }
            TransformationParams::DatePerturbation { preserve_year: _, max_days } => {
                if *max_days > 365 {
                    return ValidationResult::Invalid("Max perturbation days is too large".to_string());
                }
                ValidationResult::Valid
            }
            TransformationParams::CustomPattern { pattern, replacement } => {
                if pattern.is_empty() {
                    return ValidationResult::Invalid("Pattern cannot be empty".to_string());
                }
                if regex::Regex::new(pattern).is_err() {
                    return ValidationResult::Invalid("Invalid regex pattern".to_string());
                }
                if replacement.len() > 1000 {
                    return ValidationResult::Invalid("Replacement string is too long".to_string());
                }
                ValidationResult::Valid
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;

    #[test]
    fn test_validator_creation() {
        let validator = TransformationValidator::with_default_config();
        assert!(validator.config.pii_configs.len() > 0);
    }

    #[test]
    fn test_validate_transformation_valid() {
        let validator = TransformationValidator::with_default_config();
        let entity = PIIEntity::new(
            PIIType::Email,
            0,
            16,
            0.95,
            "test@example.com".to_string(),
        );
        
        // Email uses RedactSameLength by default, so we need to match the length
        let result = validator.validate_transformation(&entity, "test@example.com", "****************");
        assert_eq!(result, ValidationResult::Valid);
    }

    #[test]
    fn test_validate_transformation_empty_result() {
        let validator = TransformationValidator::with_default_config();
        let entity = PIIEntity::new(
            PIIType::Email,
            0,
            16,
            0.95,
            "test@example.com".to_string(),
        );
        
        let result = validator.validate_transformation(&entity, "test@example.com", "");
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }

    #[test]
    fn test_validate_transformation_too_long() {
        let validator = TransformationValidator::with_default_config();
        let entity = PIIEntity::new(
            PIIType::Email,
            0,
            16,
            0.95,
            "test@example.com".to_string(),
        );
        
        let long_text = "a".repeat(200);
        let result = validator.validate_transformation(&entity, "test@example.com", &long_text);
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }

    #[test]
    fn test_validate_leave_alone() {
        let validator = TransformationValidator::with_default_config();
        let result = validator.validate_mode_specific(TransformationMode::LeaveAlone, "hello", "hello");
        assert_eq!(result, ValidationResult::Valid);
        
        let result = validator.validate_mode_specific(TransformationMode::LeaveAlone, "hello", "world");
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }

    #[test]
    fn test_validate_redact_same_length() {
        let validator = TransformationValidator::with_default_config();
        let result = validator.validate_mode_specific(TransformationMode::RedactSameLength, "hello", "*****");
        assert_eq!(result, ValidationResult::Valid);
        
        let result = validator.validate_mode_specific(TransformationMode::RedactSameLength, "hello", "**");
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }

    #[test]
    fn test_validate_hash_substitution() {
        let validator = TransformationValidator::with_default_config();
        let result = validator.validate_mode_specific(TransformationMode::HashSubstitution, "hello", "HASH_abc123");
        assert_eq!(result, ValidationResult::Valid);
        
        let result = validator.validate_mode_specific(TransformationMode::HashSubstitution, "hello", "helloHASH");
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }

    #[test]
    fn test_validate_reversibility() {
        let validator = TransformationValidator::with_default_config();
        
        // Hash is not reversible
        let result = validator.validate_reversibility(TransformationMode::HashSubstitution, "hello", "HASH_abc");
        assert!(matches!(result, ValidationResult::Invalid(_)));
        
        // LeaveAlone is reversible
        let result = validator.validate_reversibility(TransformationMode::LeaveAlone, "hello", "hello");
        assert_eq!(result, ValidationResult::Valid);
    }

    #[test]
    fn test_validate_params_hash() {
        let validator = TransformationValidator::with_default_config();
        let params = TransformationParams::HashSubstitution {
            algorithm: "sha256".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result = validator.validate_params(&params);
        assert_eq!(result, ValidationResult::Valid);
        
        let invalid_params = TransformationParams::HashSubstitution {
            algorithm: "".to_string(),
            prefix: "HASH_".to_string(),
        };
        
        let result = validator.validate_params(&invalid_params);
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }

    #[test]
    fn test_validate_params_custom_pattern() {
        let validator = TransformationValidator::with_default_config();
        let params = TransformationParams::CustomPattern {
            pattern: r"\d+".to_string(),
            replacement: "[NUM]".to_string(),
        };
        
        let result = validator.validate_params(&params);
        assert_eq!(result, ValidationResult::Valid);
        
        let invalid_params = TransformationParams::CustomPattern {
            pattern: "[invalid".to_string(),
            replacement: "X".to_string(),
        };
        
        let result = validator.validate_params(&invalid_params);
        assert!(matches!(result, ValidationResult::Invalid(_)));
    }
}
