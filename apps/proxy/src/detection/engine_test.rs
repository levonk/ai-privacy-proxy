#[cfg(test)]
mod tests {
    use crate::detection::engine::DetectionEngine;
    use crate::detection::entity::PIIEntity;
    use crate::detection::types::PIIType;
    use crate::model::inference::ModelInference;

    #[test]
    fn test_engine_creation() {
        let model = ModelInference::new(512);
        let engine = DetectionEngine::new(model, 0.8).unwrap();
        assert_eq!(engine.confidence_threshold(), 0.8);
    }

    #[test]
    fn test_invalid_confidence_threshold() {
        let model = ModelInference::new(512);
        let result = DetectionEngine::new(model, 1.5);
        assert!(result.is_err());
        
        let model2 = ModelInference::new(512);
        let result = DetectionEngine::new(model2, -0.5);
        assert!(result.is_err());
    }

    #[test]
    fn test_set_confidence_threshold() {
        let model = ModelInference::new(512);
        let mut engine = DetectionEngine::new(model, 0.8).unwrap();
        
        engine.set_confidence_threshold(0.9).unwrap();
        assert_eq!(engine.confidence_threshold(), 0.9);
        
        let result = engine.set_confidence_threshold(1.5);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_detect_empty_text() {
        let model = ModelInference::new(512);
        let engine = DetectionEngine::new(model, 0.8).unwrap();
        
        let result = engine.detect("").await.unwrap();
        assert_eq!(result.entity_count(), 0);
        assert!(!result.has_pii());
    }

    #[tokio::test]
    async fn test_detect_simple_text() {
        let model = ModelInference::new(512);
        let engine = DetectionEngine::new(model, 0.8).unwrap();
        
        let result = engine.detect("hello world").await.unwrap();
        // Since model inference is a stub, we expect empty results
        assert_eq!(result.entity_count(), 0);
    }

    #[test]
    fn test_filter_by_confidence() {
        let model = ModelInference::new(512);
        let engine = DetectionEngine::new(model, 0.9).unwrap();
        
        // Create test entities with different confidence levels
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 20, 35, 0.85, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 40, 50, 0.75, "555-1234".to_string()),
        ];
        
        let filtered = engine.filter_by_confidence(entities);
        assert_eq!(filtered.len(), 1); // Only the 0.95 confidence entity
    }

    #[test]
    fn test_filter_all_below_threshold() {
        let model = ModelInference::new(512);
        let engine = DetectionEngine::new(model, 0.99).unwrap();
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 20, 30, 0.85, "555-1234".to_string()),
        ];
        
        let filtered = engine.filter_by_confidence(entities);
        assert_eq!(filtered.len(), 0);
    }

    #[test]
    fn test_filter_all_above_threshold() {
        let model = ModelInference::new(512);
        let engine = DetectionEngine::new(model, 0.5).unwrap();
        
        let entities = vec![
            PIIEntity::new(PIIType::Email, 0, 15, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Phone, 20, 30, 0.85, "555-1234".to_string()),
        ];
        
        let filtered = engine.filter_by_confidence(entities);
        assert_eq!(filtered.len(), 2);
    }
}
