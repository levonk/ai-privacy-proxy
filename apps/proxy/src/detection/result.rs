use crate::detection::entity::PIIEntity;
use crate::detection::types::PIIType;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// Metadata about the detection process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionMetadata {
    /// Model version used for detection
    pub model_version: String,
    /// Timestamp when detection was performed
    pub timestamp: DateTime<Utc>,
    /// Processing time in milliseconds
    pub processing_time_ms: u64,
    /// Text length in bytes
    pub text_length: usize,
    /// Number of entities detected
    pub entity_count: usize,
    /// Cache hit status
    pub cache_hit: bool,
}

impl DetectionMetadata {
    pub fn new(model_version: String, text_length: usize, processing_time: Duration) -> Self {
        Self {
            model_version,
            timestamp: Utc::now(),
            processing_time_ms: processing_time.as_millis() as u64,
            text_length,
            entity_count: 0,
            cache_hit: false,
        }
    }

    pub fn with_cache_hit(mut self) -> Self {
        self.cache_hit = true;
        self
    }
}

/// Complete detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    /// List of detected PII entities
    pub entities: Vec<PIIEntity>,
    /// Metadata about the detection process
    pub metadata: DetectionMetadata,
    /// Statistics by PII type
    pub statistics: HashMap<PIIType, PIITypeStatistics>,
}

impl DetectionResult {
    /// Create a new detection result
    pub fn new(entities: Vec<PIIEntity>, metadata: DetectionMetadata) -> Self {
        let statistics = Self::calculate_statistics(&entities);
        
        let mut result = Self {
            entities,
            metadata,
            statistics,
        };
        
        result.metadata.entity_count = result.entities.len();
        result
    }

    /// Calculate statistics by PII type
    fn calculate_statistics(entities: &[PIIEntity]) -> HashMap<PIIType, PIITypeStatistics> {
        let mut stats: HashMap<PIIType, PIITypeStatistics> = HashMap::new();

        for entity in entities {
            let entry = stats.entry(entity.pii_type).or_insert_with(|| {
                PIITypeStatistics::new(entity.pii_type)
            });
            entry.count += 1;
            entry.total_confidence += entity.confidence;
            if entity.confidence > entry.max_confidence {
                entry.max_confidence = entity.confidence;
            }
            if entry.min_confidence == 0.0 || entity.confidence < entry.min_confidence {
                entry.min_confidence = entity.confidence;
            }
        }

        // Calculate average confidence
        for stat in stats.values_mut() {
            if stat.count > 0 {
                stat.avg_confidence = stat.total_confidence / stat.count as f64;
            }
        }

        stats
    }

    /// Get entities by type
    pub fn get_entities_by_type(&self, pii_type: PIIType) -> Vec<&PIIEntity> {
        self.entities
            .iter()
            .filter(|e| e.pii_type == pii_type)
            .collect()
    }

    /// Get entities above a confidence threshold
    pub fn get_entities_above_threshold(&self, threshold: f64) -> Vec<&PIIEntity> {
        self.entities
            .iter()
            .filter(|e| e.confidence >= threshold)
            .collect()
    }

    /// Get the total number of entities
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Check if any PII was detected
    pub fn has_pii(&self) -> bool {
        !self.entities.is_empty()
    }

    /// Get the PII types detected
    pub fn detected_types(&self) -> Vec<PIIType> {
        self.statistics.keys().copied().collect()
    }
}

/// Statistics for a specific PII type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PIITypeStatistics {
    /// The PII type
    pub pii_type: PIIType,
    /// Number of entities of this type
    pub count: usize,
    /// Average confidence score
    pub avg_confidence: f64,
    /// Maximum confidence score
    pub max_confidence: f64,
    /// Minimum confidence score
    pub min_confidence: f64,
    /// Total confidence (used for average calculation)
    #[serde(skip)]
    total_confidence: f64,
}

impl PIITypeStatistics {
    fn new(pii_type: PIIType) -> Self {
        Self {
            pii_type,
            count: 0,
            avg_confidence: 0.0,
            max_confidence: 0.0,
            min_confidence: 0.0,
            total_confidence: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_detection_result_creation() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 20, 30, 0.85, "555-1234".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 30, Duration::from_millis(10));
        let result = DetectionResult::new(entities, metadata);

        assert_eq!(result.entity_count(), 2);
        assert!(result.has_pii());
        assert_eq!(result.detected_types().len(), 2);
    }

    #[test]
    fn test_get_entities_by_type() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test1@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.90, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.85, "555-1234".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 50, Duration::from_millis(10));
        let result = DetectionResult::new(entities, metadata);

        let email_entities = result.get_entities_by_type(PIIType::Email);
        assert_eq!(email_entities.len(), 2);

        let phone_entities = result.get_entities_by_type(PIIType::Phone);
        assert_eq!(phone_entities.len(), 1);
    }

    #[test]
    fn test_get_entities_above_threshold() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test1@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.75, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.85, "555-1234".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 50, Duration::from_millis(10));
        let result = DetectionResult::new(entities, metadata);

        let high_confidence = result.get_entities_above_threshold(0.8);
        assert_eq!(high_confidence.len(), 2);
    }

    #[test]
    fn test_statistics_calculation() {
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test1@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.85, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.75, "555-1234".to_string()),
        ];

        let metadata = DetectionMetadata::new("1.0.0".to_string(), 50, Duration::from_millis(10));
        let result = DetectionResult::new(entities, metadata);

        let email_stats = result.statistics.get(&PIIType::Email);
        assert!(email_stats.is_some());
        let email_stats = email_stats.unwrap();
        assert_eq!(email_stats.count, 2);
        assert!((email_stats.avg_confidence - 0.9).abs() < 0.01); // Allow floating point error
        assert_eq!(email_stats.max_confidence, 0.95);
        assert_eq!(email_stats.min_confidence, 0.85);
    }

    #[test]
    fn test_empty_detection_result() {
        let entities = vec![];
        let metadata = DetectionMetadata::new("1.0.0".to_string(), 0, Duration::from_millis(5));
        let result = DetectionResult::new(entities, metadata);

        assert_eq!(result.entity_count(), 0);
        assert!(!result.has_pii());
        assert_eq!(result.detected_types().len(), 0);
    }
}
