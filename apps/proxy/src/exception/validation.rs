use crate::exception::types::{GlobalException, PIITypeException, RegexPattern, ValidationResult};
use regex::Regex;

/// Exception validator
pub struct ExceptionValidator {
    /// Maximum allowed pattern complexity (prevents ReDoS)
    max_complexity: usize,
    /// Maximum pattern length
    max_pattern_length: usize,
    /// Forbidden pattern components (for security)
    forbidden_components: Vec<String>,
}

impl ExceptionValidator {
    /// Create a new exception validator with default settings
    pub fn new() -> Self {
        Self {
            max_complexity: 1000,
            max_pattern_length: 1000,
            forbidden_components: vec![
                "(?=.*".to_string(),  // Lookahead assertions can cause ReDoS
                "(?<!".to_string(),   // Lookbehind assertions can cause ReDoS
                "(*".to_string(),     // Possessive quantifiers
            ],
        }
    }

    /// Create a new exception validator with custom settings
    pub fn with_settings(max_complexity: usize, max_pattern_length: usize) -> Self {
        Self {
            max_complexity,
            max_pattern_length,
            forbidden_components: vec![
                "(?=.*".to_string(),
                "(?<!".to_string(),
                "(*".to_string(),
            ],
        }
    }

    /// Validate a regex pattern
    pub fn validate_pattern(&self, pattern: &str) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check pattern length
        if pattern.len() > self.max_pattern_length {
            errors.push(format!(
                "Pattern length {} exceeds maximum allowed {}",
                pattern.len(),
                self.max_pattern_length
            ));
        }

        // Check for forbidden components
        for forbidden in &self.forbidden_components {
            if pattern.contains(forbidden) {
                errors.push(format!(
                    "Pattern contains forbidden component: {}",
                    forbidden
                ));
            }
        }

        // Check for catastrophic backtracking risk
        if self.has_catastrophic_backtracking_risk(pattern) {
            warnings.push(
                "Pattern may be vulnerable to catastrophic backtracking (ReDoS)".to_string(),
            );
        }

        // Check for excessive quantifiers
        if self.has_excessive_quantifiers(pattern) {
            warnings.push("Pattern contains excessive quantifiers that may impact performance".to_string());
        }

        // Try to compile the pattern
        match Regex::new(pattern) {
            Ok(_) => {
                if errors.is_empty() {
                    ValidationResult::success().with_warnings(warnings)
                } else {
                    ValidationResult::failure(errors)
                }
            }
            Err(e) => {
                errors.push(format!("Invalid regex pattern: {}", e));
                ValidationResult::failure(errors)
            }
        }
    }

    /// Validate a regex pattern configuration
    pub fn validate_regex_pattern(&self, pattern: &RegexPattern) -> ValidationResult {
        let mut result = self.validate_pattern(&pattern.pattern);

        // Validate ID format
        if !pattern.id.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            result = ValidationResult::failure(vec![
                "Pattern ID must contain only alphanumeric characters, underscores, and hyphens".to_string(),
            ]);
        }

        // Validate priority is reasonable
        if pattern.priority > 1000 {
            result = result.with_warning("Priority value is unusually high (>1000)".to_string());
        }

        result
    }

    /// Validate a PII-type exception
    pub fn validate_pii_type_exception(&self, exception: &PIITypeException) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Validate ID format
        if !exception.id.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            errors.push(
                "Exception ID must contain only alphanumeric characters, underscores, and hyphens"
                    .to_string(),
            );
        }

        // Validate PII type format
        if !exception.pii_type.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            errors.push(
                "PII type must contain only alphanumeric characters, underscores, and hyphens".to_string(),
            );
        }

        // Validate each pattern
        for pattern in &exception.patterns {
            let pattern_result = self.validate_pattern(pattern);
            if !pattern_result.is_valid {
                errors.extend(pattern_result.errors);
            }
            warnings.extend(pattern_result.warnings);
        }

        // Validate priority
        if exception.priority > 1000 {
            warnings.push("Priority value is unusually high (>1000)".to_string());
        }

        if errors.is_empty() {
            ValidationResult::success().with_warnings(warnings)
        } else {
            ValidationResult::failure(errors)
        }
    }

    /// Validate a global exception
    pub fn validate_global_exception(&self, exception: &GlobalException) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Validate ID format
        if !exception.id.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            errors.push(
                "Exception ID must contain only alphanumeric characters, underscores, and hyphens"
                    .to_string(),
            );
        }

        // Validate each pattern
        for pattern in &exception.patterns {
            let pattern_result = self.validate_pattern(pattern);
            if !pattern_result.is_valid {
                errors.extend(pattern_result.errors);
            }
            warnings.extend(pattern_result.warnings);
        }

        // Validate priority
        if exception.priority > 1000 {
            warnings.push("Priority value is unusually high (>1000)".to_string());
        }

        if errors.is_empty() {
            ValidationResult::success().with_warnings(warnings)
        } else {
            ValidationResult::failure(errors)
        }
    }

    /// Check if pattern has catastrophic backtracking risk
    fn has_catastrophic_backtracking_risk(&self, pattern: &str) -> bool {
        // Check for nested quantifiers
        let nested_quantifiers = [
            r"*+", r"++", r"?+", r"**", r"+*", r"?*", r"*?", r"+?", r"??",
        ];
        for nested in &nested_quantifiers {
            if pattern.contains(nested) {
                return true;
            }
        }

        // Check for alternation with overlapping patterns
        if pattern.contains('|') {
            // Multiple alternations can be risky
            let count = pattern.matches('|').count();
            if count > 5 {
                return true;
            }
        }

        // Check for character classes with many ranges
        if pattern.contains('[') && pattern.contains('-') {
            return true;
        }

        false
    }

    /// Check if pattern has excessive quantifiers
    fn has_excessive_quantifiers(&self, pattern: &str) -> bool {
        let quantifiers = ['*', '+', '?', '{'];
        let count = pattern.chars().filter(|c| quantifiers.contains(c)).count();
        count > 20
    }

    /// Sanitize a pattern by removing potentially dangerous components
    pub fn sanitize_pattern(&self, pattern: &str) -> String {
        let mut sanitized = pattern.to_string();

        // Remove forbidden components
        for forbidden in &self.forbidden_components {
            sanitized = sanitized.replace(forbidden, "");
        }

        sanitized
    }
}

impl Default for ExceptionValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_valid_pattern() {
        let validator = ExceptionValidator::new();
        let result = validator.validate_pattern(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b");
        
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_invalid_pattern() {
        let validator = ExceptionValidator::new();
        let result = validator.validate_pattern(r"[invalid(regex");
        
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_validate_pattern_too_long() {
        let validator = ExceptionValidator::with_settings(10, 10);
        let long_pattern = "a".repeat(100);
        let result = validator.validate_pattern(&long_pattern);
        
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_validate_forbidden_components() {
        let validator = ExceptionValidator::new();
        let result = validator.validate_pattern(r"(?=.*test)");
        
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_validate_regex_pattern() {
        let validator = ExceptionValidator::new();
        let pattern = RegexPattern::new(
            "test_id".to_string(),
            r"\btest\b".to_string(),
            "Test pattern".to_string(),
            10,
        ).unwrap();
        
        let result = validator.validate_regex_pattern(&pattern);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_pii_type_exception() {
        let validator = ExceptionValidator::new();
        let exception = PIITypeException {
            id: "test_exception".to_string(),
            pii_type: "email".to_string(),
            patterns: vec![r"\btest@example\.com\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
        };
        
        let result = validator.validate_pii_type_exception(&exception);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_global_exception() {
        let validator = ExceptionValidator::new();
        let exception = GlobalException {
            id: "test_exception".to_string(),
            patterns: vec![r"\btest\b".to_string()],
            description: "Test exception".to_string(),
            priority: 10,
            apply_to_all_contexts: true,
        };
        
        let result = validator.validate_global_exception(&exception);
        assert!(result.is_valid);
    }

    #[test]
    fn test_sanitize_pattern() {
        let validator = ExceptionValidator::new();
        let pattern = r"(?=.*test)\btest\b";
        let sanitized = validator.sanitize_pattern(pattern);
        
        assert!(!sanitized.contains("(?=.*"));
        assert!(sanitized.contains(r"\btest\b"));
    }

    #[test]
    fn test_catastrophic_backtracking_detection() {
        let validator = ExceptionValidator::new();
        
        // Pattern with nested quantifiers (this implementation detects specific patterns)
        assert!(validator.has_catastrophic_backtracking_risk(r"a*+"));
        
        // Pattern with many alternations
        assert!(validator.has_catastrophic_backtracking_risk(r"a|b|c|d|e|f|g|h"));
        
        // Safe pattern
        assert!(!validator.has_catastrophic_backtracking_risk(r"\btest\b"));
    }
}
