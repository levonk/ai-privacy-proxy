use crate::detection::entity::PIIEntity;
use crate::detection::types::PIIType;

/// Confidence filter for PII entities
pub struct ConfidenceFilter {
    threshold: f64,
}

impl ConfidenceFilter {
    /// Create a new confidence filter
    pub fn new(threshold: f64) -> Self {
        Self { threshold }
    }

    /// Filter entities by confidence threshold
    pub fn filter(&self, entities: Vec<PIIEntity>) -> Vec<PIIEntity> {
        entities
            .into_iter()
            .filter(|e| e.confidence >= self.threshold)
            .collect()
    }

    /// Filter entities by confidence threshold for a specific PII type
    pub fn filter_by_type(&self, entities: Vec<PIIEntity>, pii_type: PIIType) -> Vec<PIIEntity> {
        entities
            .into_iter()
            .filter(|e| e.pii_type == pii_type && e.confidence >= self.threshold)
            .collect()
    }

    /// Set a new confidence threshold
    pub fn set_threshold(&mut self, threshold: f64) {
        self.threshold = threshold;
    }

    /// Get the current confidence threshold
    pub fn threshold(&self) -> f64 {
        self.threshold
    }
}

impl Default for ConfidenceFilter {
    fn default() -> Self {
        Self::new(0.8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confidence_filter() {
        let filter = ConfidenceFilter::new(0.8);
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.75, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.85, "555-1234".to_string()),
        ];
        
        let filtered = filter.filter(entities);
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_filter_by_type() {
        let filter = ConfidenceFilter::new(0.8);
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.75, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.85, "555-1234".to_string()),
        ];
        
        let filtered = filter.filter_by_type(entities, PIIType::Email);
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_set_threshold() {
        let mut filter = ConfidenceFilter::new(0.8);
        filter.set_threshold(0.9);
        assert_eq!(filter.threshold(), 0.9);
    }
}
