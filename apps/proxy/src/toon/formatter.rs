use crate::detection::result::DetectionResult;
use crate::toon::config::ToonConfig;
use crate::toon::serialize::{serialize_to_toon, serialize_to_toon_with_options};
use anyhow::Result;
use toon_format::{Delimiter, Indent};

/// TOON output formatter for detection results
pub struct ToonFormatter {
    config: ToonConfig,
}

impl ToonFormatter {
    /// Create a new TOON formatter with default configuration
    pub fn new() -> Self {
        Self {
            config: ToonConfig::default(),
        }
    }

    /// Create a new TOON formatter with custom configuration
    pub fn with_config(config: ToonConfig) -> Self {
        Self { config }
    }

    /// Format a detection result to TOON string
    pub fn format(&self, result: DetectionResult) -> Result<String> {
        serialize_to_toon_with_options(
            result,
            self.config.delimiter,
            self.config.indent.clone(),
        )
    }

    /// Format a detection result to TOON string with pretty printing
    pub fn format_pretty(&self, result: DetectionResult) -> Result<String> {
        serialize_to_toon_with_options(
            result,
            self.config.delimiter,
            Indent::Spaces(4),
        )
    }

    /// Format a detection result to TOON string with minimal formatting
    pub fn format_compact(&self, result: DetectionResult) -> Result<String> {
        serialize_to_toon_with_options(
            result,
            self.config.delimiter,
            Indent::Spaces(0),
        )
    }
}

impl Default for ToonFormatter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::entity::PIIEntity;
    use crate::detection::result::{DetectionMetadata, DetectionResult};
    use crate::detection::types::PIIType;
    use std::time::Duration;

    #[test]
    fn test_formatter_default() {
        let formatter = ToonFormatter::new();
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 15, Duration::from_millis(5));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = formatter.format(detection_result).unwrap();
        assert!(toon_string.contains("format_version"));
    }

    #[test]
    fn test_formatter_pretty() {
        let formatter = ToonFormatter::new();
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 15, Duration::from_millis(5));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = formatter.format_pretty(detection_result).unwrap();
        assert!(toon_string.contains("format_version"));
    }

    #[test]
    fn test_formatter_compact() {
        let formatter = ToonFormatter::new();
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 15, Duration::from_millis(5));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_string = formatter.format_compact(detection_result).unwrap();
        assert!(toon_string.contains("format_version"));
    }
}
