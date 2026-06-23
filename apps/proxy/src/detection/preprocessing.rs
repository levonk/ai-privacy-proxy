/// Text preprocessing for PII detection
pub struct Preprocessor;

impl Preprocessor {
    /// Create a new preprocessor
    pub fn new() -> Self {
        Self
    }

    /// Preprocess text for model inference
    pub fn preprocess(&self, text: &str) -> String {
        // Normalize line endings first
        let normalized = self.normalize_line_endings(text);
        
        // Normalize whitespace (but preserve newlines)
        let normalized = self.normalize_whitespace_preserving_newlines(&normalized);
        
        // Trim leading/trailing whitespace
        normalized.trim().to_string()
    }

    /// Normalize whitespace but preserve newlines
    fn normalize_whitespace_preserving_newlines(&self, text: &str) -> String {
        text.split('\n')
            .map(|line| line.split_whitespace().collect::<Vec<&str>>().join(" "))
            .collect::<Vec<String>>()
            .join("\n")
    }

    /// Normalize whitespace sequences to single spaces
    fn normalize_whitespace(&self, text: &str) -> String {
        text.split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ")
    }

    /// Normalize line endings to LF
    fn normalize_line_endings(&self, text: &str) -> String {
        text.replace("\r\n", "\n").replace('\r', "\n")
    }

    /// Validate text for processing
    pub fn validate(&self, text: &str) -> Result<(), String> {
        if text.is_empty() {
            return Err("Text cannot be empty".to_string());
        }
        
        if text.len() > 1_000_000 {
            return Err("Text exceeds maximum length of 1MB".to_string());
        }
        
        Ok(())
    }
}

impl Default for Preprocessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_normalizes_whitespace() {
        let preprocessor = Preprocessor::new();
        let input = "hello   world  test";
        let output = preprocessor.preprocess(input);
        assert_eq!(output, "hello world test");
    }

    #[test]
    fn test_preprocess_normalizes_line_endings() {
        let preprocessor = Preprocessor::new();
        let input = "line1\r\nline2\rline3";
        let output = preprocessor.preprocess(input);
        assert_eq!(output, "line1\nline2\nline3");
    }

    #[test]
    fn test_preprocess_preserves_newlines() {
        let preprocessor = Preprocessor::new();
        let input = "line1\nline2\nline3";
        let output = preprocessor.preprocess(input);
        assert_eq!(output, "line1\nline2\nline3");
    }

    #[test]
    fn test_preprocess_trims_whitespace() {
        let preprocessor = Preprocessor::new();
        let input = "  hello world  ";
        let output = preprocessor.preprocess(input);
        assert_eq!(output, "hello world");
    }

    #[test]
    fn test_validate_empty_text() {
        let preprocessor = Preprocessor::new();
        let result = preprocessor.validate("");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_too_long_text() {
        let preprocessor = Preprocessor::new();
        let long_text = "a".repeat(1_000_001);
        let result = preprocessor.validate(&long_text);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_valid_text() {
        let preprocessor = Preprocessor::new();
        let result = preprocessor.validate("valid text");
        assert!(result.is_ok());
    }
}
