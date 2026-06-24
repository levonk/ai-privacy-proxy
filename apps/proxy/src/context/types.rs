use serde::{Deserialize, Serialize};
use std::fmt;

/// Context types for PII detection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContextType {
    /// Historical context - dates/events before a threshold
    Historical,
    /// Personal context - user's own personal data
    Personal,
    /// Business context - business-related data
    Business,
    /// Public context - publicly available information
    Public,
    /// User reference - references to the user themselves
    UserReference,
}

impl fmt::Display for ContextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContextType::Historical => write!(f, "HISTORICAL"),
            ContextType::Personal => write!(f, "PERSONAL"),
            ContextType::Business => write!(f, "BUSINESS"),
            ContextType::Public => write!(f, "PUBLIC"),
            ContextType::UserReference => write!(f, "USER_REFERENCE"),
        }
    }
}

impl ContextType {
    /// Get all context types
    pub fn all() -> Vec<ContextType> {
        vec![
            ContextType::Historical,
            ContextType::Personal,
            ContextType::Business,
            ContextType::Public,
            ContextType::UserReference,
        ]
    }

    /// Get the count of context types
    pub fn count() -> usize {
        Self::all().len()
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<ContextType> {
        match s.to_uppercase().as_str() {
            "HISTORICAL" => Some(ContextType::Historical),
            "PERSONAL" => Some(ContextType::Personal),
            "BUSINESS" => Some(ContextType::Business),
            "PUBLIC" => Some(ContextType::Public),
            "USER_REFERENCE" => Some(ContextType::UserReference),
            _ => None,
        }
    }
}

/// Context analysis result for a PII entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextResult {
    /// The detected context type
    pub context_type: ContextType,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// Reason for the context classification
    pub reason: String,
}

impl ContextResult {
    /// Create a new context result
    pub fn new(context_type: ContextType, confidence: f64, reason: String) -> Self {
        Self {
            context_type,
            confidence,
            reason,
        }
    }

    /// Check if the context is high confidence
    pub fn is_high_confidence(&self, threshold: f64) -> bool {
        self.confidence >= threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_type_count() {
        assert_eq!(ContextType::count(), 5);
    }

    #[test]
    fn test_context_type_display() {
        assert_eq!(ContextType::Historical.to_string(), "HISTORICAL");
        assert_eq!(ContextType::Personal.to_string(), "PERSONAL");
    }

    #[test]
    fn test_context_type_from_str() {
        assert_eq!(ContextType::from_str("HISTORICAL"), Some(ContextType::Historical));
        assert_eq!(ContextType::from_str("historical"), Some(ContextType::Historical));
        assert_eq!(ContextType::from_str("INVALID"), None);
    }

    #[test]
    fn test_context_result() {
        let result = ContextResult::new(
            ContextType::Historical,
            0.95,
            "Date is before threshold".to_string(),
        );
        assert_eq!(result.context_type, ContextType::Historical);
        assert_eq!(result.confidence, 0.95);
        assert!(result.is_high_confidence(0.9));
        assert!(!result.is_high_confidence(0.96));
    }
}
