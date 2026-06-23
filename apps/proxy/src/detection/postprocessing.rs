use crate::detection::entity::PIIEntity;

/// Post-processing for detection results
pub struct Postprocessor {
    merge_overlapping: bool,
    min_confidence: f64,
}

impl Postprocessor {
    /// Create a new postprocessor
    pub fn new() -> Self {
        Self {
            merge_overlapping: true,
            min_confidence: 0.0,
        }
    }

    /// Enable or disable overlapping entity merging
    pub fn with_merge_overlapping(mut self, enabled: bool) -> Self {
        self.merge_overlapping = enabled;
        self
    }

    /// Set minimum confidence threshold
    pub fn with_min_confidence(mut self, threshold: f64) -> Self {
        self.min_confidence = threshold;
        self
    }

    /// Post-process entities
    pub fn process(&self, entities: Vec<PIIEntity>) -> Vec<PIIEntity> {
        let mut processed = entities;
        
        // Filter by minimum confidence
        if self.min_confidence > 0.0 {
            processed = processed
                .into_iter()
                .filter(|e| e.confidence >= self.min_confidence)
                .collect();
        }
        
        // Merge overlapping entities if enabled
        if self.merge_overlapping {
            processed = self.merge_overlapping_entities(processed);
        }
        
        processed
    }

    /// Merge overlapping entities of the same type
    fn merge_overlapping_entities(&self, mut entities: Vec<PIIEntity>) -> Vec<PIIEntity> {
        if entities.is_empty() {
            return entities;
        }
        
        // Sort by start position
        entities.sort_by_key(|e| e.start);
        
        let mut merged = Vec::new();
        let mut current = entities.remove(0);
        
        for entity in entities {
            if let Some(merged_entity) = current.merge(&entity) {
                current = merged_entity;
            } else {
                merged.push(current);
                current = entity;
            }
        }
        
        merged.push(current);
        merged
    }
}

impl Default for Postprocessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;

    #[test]
    fn test_postprocessor_default() {
        let postprocessor = Postprocessor::new();
        assert!(postprocessor.merge_overlapping);
        assert_eq!(postprocessor.min_confidence, 0.0);
    }

    #[test]
    fn test_postprocessor_with_merge_overlapping() {
        let postprocessor = Postprocessor::new().with_merge_overlapping(false);
        assert!(!postprocessor.merge_overlapping);
    }

    #[test]
    fn test_postprocessor_with_min_confidence() {
        let postprocessor = Postprocessor::new().with_min_confidence(0.8);
        assert_eq!(postprocessor.min_confidence, 0.8);
    }

    #[test]
    fn test_process_with_min_confidence() {
        let postprocessor = Postprocessor::new().with_min_confidence(0.8);
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.75, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.85, "555-1234".to_string()),
        ];
        
        let processed = postprocessor.process(entities);
        assert_eq!(processed.len(), 2);
    }

    #[test]
    fn test_merge_overlapping_entities() {
        let postprocessor = Postprocessor::new().with_merge_overlapping(true);
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 10, 20, 0.9, "test1".to_string()),
            PIIEntity::new(PIIType::Email, 15, 25, 0.8, "test2".to_string()),
            PIIEntity::new(PIIType::Phone, 30, 40, 0.7, "555-1234".to_string()),
        ];
        
        let processed = postprocessor.process(entities);
        assert_eq!(processed.len(), 2); // Merged email entities + phone
    }

    #[test]
    fn test_no_merge_when_disabled() {
        let postprocessor = Postprocessor::new().with_merge_overlapping(false);
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 10, 20, 0.9, "test1".to_string()),
            PIIEntity::new(PIIType::Email, 15, 25, 0.8, "test2".to_string()),
        ];
        
        let processed = postprocessor.process(entities);
        assert_eq!(processed.len(), 2); // No merging
    }
}
