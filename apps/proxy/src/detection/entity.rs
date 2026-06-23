use crate::detection::types::PIIType;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a single PII entity detected in text
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PIIEntity {
    /// The type of PII detected
    pub pii_type: PIIType,
    /// Start byte offset in the original text
    pub start: usize,
    /// End byte offset in the original text (exclusive)
    pub end: usize,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// The actual detected text (for validation, not for logging)
    #[serde(skip)]
    pub text: String,
}

impl PIIEntity {
    /// Create a new PII entity
    pub fn new(pii_type: PIIType, start: usize, end: usize, confidence: f64, text: String) -> Self {
        Self {
            pii_type,
            start,
            end,
            confidence,
            text,
        }
    }

    /// Get the length of the detected entity in bytes
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Check if the entity is empty
    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }

    /// Validate the entity structure
    pub fn validate(&self) -> Result<(), String> {
        if self.start >= self.end {
            return Err(format!("Invalid byte offsets: start ({}) >= end ({})", self.start, self.end));
        }
        if self.confidence < 0.0 || self.confidence > 1.0 {
            return Err(format!("Invalid confidence score: {}", self.confidence));
        }
        if self.text.len() != self.len() {
            return Err(format!(
                "Text length ({}) does not match byte offset range ({})",
                self.text.len(),
                self.len()
            ));
        }
        Ok(())
    }

    /// Check if this entity overlaps with another
    pub fn overlaps(&self, other: &PIIEntity) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Check if this entity contains another
    pub fn contains(&self, other: &PIIEntity) -> bool {
        self.start <= other.start && self.end >= other.end
    }

    /// Merge overlapping entities (if they are the same type)
    pub fn merge(&self, other: &PIIEntity) -> Option<PIIEntity> {
        if self.pii_type != other.pii_type {
            return None;
        }
        
        if !self.overlaps(other) {
            return None;
        }

        let new_start = self.start.min(other.start);
        let new_end = self.end.max(other.end);
        let new_confidence = self.confidence.max(other.confidence);
        
        // Merge text (this is approximate for overlapping entities)
        let new_text = if self.start <= other.start {
            format!("{}{}", self.text, &other.text[(self.end - other.start).max(0)..])
        } else {
            format!("{}{}", other.text, &self.text[(other.end - self.start).max(0)..])
        };

        Some(PIIEntity::new(
            self.pii_type,
            new_start,
            new_end,
            new_confidence,
            new_text,
        ))
    }
}

impl fmt::Display for PIIEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}[{}..{}] (confidence: {:.2})",
            self.pii_type, self.start, self.end, self.confidence
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_creation() {
        let entity = PIIEntity::new(
            PIIType::Email,
            10,
            25,
            0.95,
            "test@example.com".to_string(),
        );
        
        assert_eq!(entity.pii_type, PIIType::Email);
        assert_eq!(entity.start, 10);
        assert_eq!(entity.end, 25);
        assert_eq!(entity.confidence, 0.95);
        assert_eq!(entity.len(), 15);
    }

    #[test]
    fn test_entity_validation() {
        let valid_entity = PIIEntity::new(
            PIIType::Email,
            0,
            16, // "test@example.com" is 16 characters
            0.95,
            "test@example.com".to_string(),
        );
        assert!(valid_entity.validate().is_ok());

        let invalid_offsets = PIIEntity::new(
            PIIType::Email,
            25,
            10,
            0.95,
            "test@example.com".to_string(),
        );
        assert!(invalid_offsets.validate().is_err());

        let invalid_confidence = PIIEntity::new(
            PIIType::Email,
            10,
            25,
            1.5,
            "test@example.com".to_string(),
        );
        assert!(invalid_confidence.validate().is_err());
    }

    #[test]
    fn test_entity_overlap() {
        let entity1 = PIIEntity::new(PIIType::Email, 10, 20, 0.9, "test1".to_string());
        let entity2 = PIIEntity::new(PIIType::Email, 15, 25, 0.8, "test2".to_string());
        let entity3 = PIIEntity::new(PIIType::Email, 25, 35, 0.7, "test3".to_string());

        assert!(entity1.overlaps(&entity2));
        assert!(!entity1.overlaps(&entity3));
    }

    #[test]
    fn test_entity_contains() {
        let entity1 = PIIEntity::new(PIIType::Email, 10, 30, 0.9, "test1".to_string());
        let entity2 = PIIEntity::new(PIIType::Email, 15, 25, 0.8, "test2".to_string());
        let entity3 = PIIEntity::new(PIIType::Email, 35, 45, 0.7, "test3".to_string());

        assert!(entity1.contains(&entity2));
        assert!(!entity1.contains(&entity3));
    }

    #[test]
    fn test_entity_merge() {
        let entity1 = PIIEntity::new(PIIType::Email, 10, 20, 0.9, "test1".to_string());
        let entity2 = PIIEntity::new(PIIType::Email, 15, 25, 0.8, "test2".to_string());
        
        let merged = entity1.merge(&entity2);
        assert!(merged.is_some());
        
        let merged_entity = merged.unwrap();
        assert_eq!(merged_entity.start, 10);
        assert_eq!(merged_entity.end, 25);
        assert_eq!(merged_entity.confidence, 0.9);
    }

    #[test]
    fn test_entity_merge_different_types() {
        let entity1 = PIIEntity::new(PIIType::Email, 10, 20, 0.9, "test1".to_string());
        let entity2 = PIIEntity::new(PIIType::Phone, 15, 25, 0.8, "test2".to_string());
        
        let merged = entity1.merge(&entity2);
        assert!(merged.is_none());
    }
}
