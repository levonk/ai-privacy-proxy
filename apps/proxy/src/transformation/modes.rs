use serde::{Deserialize, Serialize};
use std::fmt;

/// Transformation modes for PII redaction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TransformationMode {
    /// Leave the PII unchanged
    LeaveAlone,
    /// Replace with a hash-based placeholder
    HashSubstitution,
    /// Replace with asterisks of the same length
    RedactSameLength,
    /// Replace with a fixed number of asterisks
    RedactFixedLength,
    /// Show first and last characters, mask the rest
    MaskFirstLast,
    /// Perturb dates while preserving year
    DatePerturbation,
    /// Apply custom regex pattern replacement
    CustomPattern,
}

impl fmt::Display for TransformationMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransformationMode::LeaveAlone => write!(f, "LEAVE_ALONE"),
            TransformationMode::HashSubstitution => write!(f, "HASH_SUBSTITUTION"),
            TransformationMode::RedactSameLength => write!(f, "REDACT_SAME_LENGTH"),
            TransformationMode::RedactFixedLength => write!(f, "REDACT_FIXED_LENGTH"),
            TransformationMode::MaskFirstLast => write!(f, "MASK_FIRST_LAST"),
            TransformationMode::DatePerturbation => write!(f, "DATE_PERTURBATION"),
            TransformationMode::CustomPattern => write!(f, "CUSTOM_PATTERN"),
        }
    }
}

impl TransformationMode {
    /// Get all transformation modes
    pub fn all() -> Vec<TransformationMode> {
        vec![
            TransformationMode::LeaveAlone,
            TransformationMode::HashSubstitution,
            TransformationMode::RedactSameLength,
            TransformationMode::RedactFixedLength,
            TransformationMode::MaskFirstLast,
            TransformationMode::DatePerturbation,
            TransformationMode::CustomPattern,
        ]
    }

    /// Get the count of transformation modes
    pub fn count() -> usize {
        Self::all().len()
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<TransformationMode> {
        match s.to_uppercase().as_str() {
            "LEAVE_ALONE" => Some(TransformationMode::LeaveAlone),
            "HASH_SUBSTITUTION" => Some(TransformationMode::HashSubstitution),
            "REDACT_SAME_LENGTH" => Some(TransformationMode::RedactSameLength),
            "REDACT_FIXED_LENGTH" => Some(TransformationMode::RedactFixedLength),
            "MASK_FIRST_LAST" => Some(TransformationMode::MaskFirstLast),
            "DATE_PERTURBATION" => Some(TransformationMode::DatePerturbation),
            "CUSTOM_PATTERN" => Some(TransformationMode::CustomPattern),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transformation_mode_count() {
        assert_eq!(TransformationMode::count(), 7);
    }

    #[test]
    fn test_transformation_mode_display() {
        assert_eq!(TransformationMode::HashSubstitution.to_string(), "HASH_SUBSTITUTION");
        assert_eq!(TransformationMode::RedactSameLength.to_string(), "REDACT_SAME_LENGTH");
    }

    #[test]
    fn test_transformation_mode_from_str() {
        assert_eq!(TransformationMode::from_str("HASH_SUBSTITUTION"), Some(TransformationMode::HashSubstitution));
        assert_eq!(TransformationMode::from_str("hash_substitution"), Some(TransformationMode::HashSubstitution));
        assert_eq!(TransformationMode::from_str("INVALID"), None);
    }

    #[test]
    fn test_transformation_mode_serialization() {
        let mode = TransformationMode::HashSubstitution;
        let serialized = serde_json::to_string(&mode).unwrap();
        assert_eq!(serialized, "\"HASH_SUBSTITUTION\"");
        
        let deserialized: TransformationMode = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, TransformationMode::HashSubstitution);
    }
}
