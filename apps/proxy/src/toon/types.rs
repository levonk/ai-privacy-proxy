use crate::detection::entity::PIIEntity;
use crate::detection::result::{DetectionMetadata, DetectionResult, PIITypeStatistics};
use crate::detection::types::PIIType;
use serde::{Deserialize, Serialize};

/// TOON-compatible output structure for detection results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToonDetectionOutput {
    /// Detection results in TOON format
    pub results: ToonDetectionResult,
    /// Output format version
    pub format_version: String,
    /// Output timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// TOON-formatted detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToonDetectionResult {
    /// List of detected PII entities
    pub entities: Vec<ToonPIIEntity>,
    /// Detection metadata
    pub metadata: ToonDetectionMetadata,
    /// Statistics by PII type
    pub statistics: Vec<ToonPIITypeStatistics>,
}

/// TOON-formatted PII entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToonPIIEntity {
    /// PII type
    pub pii_type: String,
    /// Start offset in text
    pub start: usize,
    /// End offset in text
    pub end: usize,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// Detected text (masked if sensitive)
    pub text: String,
}

/// TOON-formatted detection metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToonDetectionMetadata {
    /// Model version
    pub model_version: String,
    /// Detection timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Processing time in milliseconds
    pub processing_time_ms: u64,
    /// Text length in bytes
    pub text_length: usize,
    /// Number of entities detected
    pub entity_count: usize,
    /// Cache hit status
    pub cache_hit: bool,
}

/// TOON-formatted PII type statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToonPIITypeStatistics {
    /// PII type
    pub pii_type: String,
    /// Number of entities
    pub count: usize,
    /// Average confidence
    pub avg_confidence: f64,
    /// Maximum confidence
    pub max_confidence: f64,
    /// Minimum confidence
    pub min_confidence: f64,
}

impl From<DetectionResult> for ToonDetectionResult {
    fn from(result: DetectionResult) -> Self {
        Self {
            entities: result.entities.into_iter().map(ToonPIIEntity::from).collect(),
            metadata: ToonDetectionMetadata::from(result.metadata),
            statistics: result
                .statistics
                .into_iter()
                .map(ToonPIITypeStatistics::from)
                .collect(),
        }
    }
}

impl From<PIIEntity> for ToonPIIEntity {
    fn from(entity: PIIEntity) -> Self {
        Self {
            pii_type: entity.pii_type.to_string(),
            start: entity.start,
            end: entity.end,
            confidence: entity.confidence,
            text: entity.text,
        }
    }
}

impl From<DetectionMetadata> for ToonDetectionMetadata {
    fn from(metadata: DetectionMetadata) -> Self {
        Self {
            model_version: metadata.model_version,
            timestamp: metadata.timestamp,
            processing_time_ms: metadata.processing_time_ms,
            text_length: metadata.text_length,
            entity_count: metadata.entity_count,
            cache_hit: metadata.cache_hit,
        }
    }
}

impl From<(PIIType, PIITypeStatistics)> for ToonPIITypeStatistics {
    fn from((pii_type, stats): (PIIType, PIITypeStatistics)) -> Self {
        Self {
            pii_type: pii_type.to_string(),
            count: stats.count,
            avg_confidence: stats.avg_confidence,
            max_confidence: stats.max_confidence,
            min_confidence: stats.min_confidence,
        }
    }
}

impl ToonDetectionOutput {
    /// Create a new TOON output from a detection result
    pub fn from_detection_result(result: DetectionResult) -> Self {
        Self {
            results: ToonDetectionResult::from(result),
            format_version: "1.0".to_string(),
            timestamp: chrono::Utc::now(),
        }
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
    fn test_toon_detection_output_creation() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 20, 30, 0.85, "555-1234".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 30, Duration::from_millis(10));
        let detection_result = DetectionResult::new(entities, metadata);

        let toon_output = ToonDetectionOutput::from_detection_result(detection_result);

        assert_eq!(toon_output.format_version, "1.0");
        assert_eq!(toon_output.results.entities.len(), 2);
        assert_eq!(toon_output.results.metadata.entity_count, 2);
    }

    #[test]
    fn test_toon_pii_entity_conversion() {
        let entity = PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string());
        let toon_entity = ToonPIIEntity::from(entity);

        assert_eq!(toon_entity.pii_type, "EMAIL");
        assert_eq!(toon_entity.start, 0);
        assert_eq!(toon_entity.end, 15);
        assert_eq!(toon_entity.confidence, 0.95);
        assert_eq!(toon_entity.text, "test@example.com");
    }

    #[test]
    fn test_toon_metadata_conversion() {
        let metadata = DetectionMetadata::new("1.0.0".to_string(), 100, Duration::from_millis(50));
        let toon_metadata = ToonDetectionMetadata::from(metadata);

        assert_eq!(toon_metadata.model_version, "1.0.0");
        assert_eq!(toon_metadata.text_length, 100);
        assert_eq!(toon_metadata.processing_time_ms, 50);
        assert!(!toon_metadata.cache_hit);
    }
}
