use crate::context::types::{ContextResult, ContextType};
use std::collections::HashSet;

/// User reference detector
pub struct UserReferenceDetector {
    /// Set of user identifiers (names, emails, etc.)
    user_identifiers: HashSet<String>,
}

impl UserReferenceDetector {
    /// Create a new user reference detector
    pub fn new() -> Self {
        Self {
            user_identifiers: HashSet::new(),
        }
    }

    /// Create a new user reference detector with predefined identifiers
    pub fn with_identifiers(identifiers: Vec<String>) -> Self {
        let mut user_identifiers = HashSet::new();
        for identifier in identifiers {
            user_identifiers.insert(identifier.to_lowercase());
        }

        Self { user_identifiers }
    }

    /// Add a user identifier
    pub fn add_identifier(&mut self, identifier: String) {
        self.user_identifiers.insert(identifier.to_lowercase());
    }

    /// Add multiple user identifiers
    pub fn add_identifiers(&mut self, identifiers: Vec<String>) {
        for identifier in identifiers {
            self.add_identifier(identifier);
        }
    }

    /// Check if a text references the user
    pub fn is_user_reference(&self, text: &str) -> bool {
        let text_lower = text.to_lowercase();
        
        // Check for exact matches
        if self.user_identifiers.contains(&text_lower) {
            return true;
        }

        // Check for partial matches (e.g., "John" in "John Smith")
        for identifier in &self.user_identifiers {
            if text_lower.contains(identifier) && identifier.len() > 3 {
                return true;
            }
        }

        false
    }

    /// Analyze text and return context result
    pub fn analyze_text(&self, text: &str) -> ContextResult {
        if self.is_user_reference(text) {
            ContextResult::new(
                ContextType::UserReference,
                0.9,
                "Text contains reference to user's own data".to_string(),
            )
        } else {
            ContextResult::new(
                ContextType::Personal,
                0.6,
                "Text does not appear to reference user's own data".to_string(),
            )
        }
    }

    /// Get the count of user identifiers
    pub fn count(&self) -> usize {
        self.user_identifiers.len()
    }

    /// Check if the detector has any identifiers
    pub fn is_empty(&self) -> bool {
        self.user_identifiers.is_empty()
    }
}

impl Default for UserReferenceDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_reference_detector_default() {
        let detector = UserReferenceDetector::new();
        assert_eq!(detector.count(), 0);
        assert!(detector.is_empty());
    }

    #[test]
    fn test_user_reference_detector_with_identifiers() {
        let detector = UserReferenceDetector::with_identifiers(vec![
            "john@example.com".to_string(),
            "John Smith".to_string(),
        ]);
        assert_eq!(detector.count(), 2);
        assert!(!detector.is_empty());
    }

    #[test]
    fn test_add_identifier() {
        let mut detector = UserReferenceDetector::new();
        detector.add_identifier("john@example.com".to_string());
        
        assert_eq!(detector.count(), 1);
        assert!(detector.is_user_reference("john@example.com"));
        assert!(detector.is_user_reference("JOHN@EXAMPLE.COM")); // Case insensitive
    }

    #[test]
    fn test_add_identifiers() {
        let mut detector = UserReferenceDetector::new();
        detector.add_identifiers(vec![
            "john@example.com".to_string(),
            "John Smith".to_string(),
            "jsmith".to_string(),
        ]);
        
        assert_eq!(detector.count(), 3);
    }

    #[test]
    fn test_is_user_reference_exact() {
        let detector = UserReferenceDetector::with_identifiers(vec![
            "john@example.com".to_string(),
        ]);
        
        assert!(detector.is_user_reference("john@example.com"));
        assert!(!detector.is_user_reference("jane@example.com"));
    }

    #[test]
    fn test_is_user_reference_partial() {
        let detector = UserReferenceDetector::with_identifiers(vec![
            "John Smith".to_string(),
        ]);
        
        assert!(detector.is_user_reference("John Smith"));
        assert!(detector.is_user_reference("John Smith's account"));
        assert!(!detector.is_user_reference("Jane Smith"));
    }

    #[test]
    fn test_analyze_text_user_reference() {
        let detector = UserReferenceDetector::with_identifiers(vec![
            "john@example.com".to_string(),
        ]);
        
        let result = detector.analyze_text("Contact john@example.com for details");
        assert_eq!(result.context_type, ContextType::UserReference);
        assert!(result.confidence >= 0.8);
    }

    #[test]
    fn test_analyze_text_no_reference() {
        let detector = UserReferenceDetector::with_identifiers(vec![
            "john@example.com".to_string(),
        ]);
        
        let result = detector.analyze_text("Contact jane@example.com for details");
        assert_eq!(result.context_type, ContextType::Personal);
        assert!(result.confidence < 0.8);
    }
}
