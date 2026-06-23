#[cfg(test)]
mod tests {
    use crate::detection::entity::PIIEntity;
    use crate::detection::types::PIIType;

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

    #[test]
    fn test_entity_empty() {
        let entity = PIIEntity::new(PIIType::Email, 10, 10, 0.9, "".to_string());
        assert!(entity.is_empty());
        
        let entity2 = PIIEntity::new(PIIType::Email, 10, 20, 0.9, "test".to_string());
        assert!(!entity2.is_empty());
    }

    #[test]
    fn test_entity_serialization() {
        let entity = PIIEntity::new(
            PIIType::Email,
            10,
            25,
            0.95,
            "test@example.com".to_string(),
        );
        
        let serialized = serde_json::to_string(&entity).unwrap();
        assert!(serialized.contains("EMAIL"));
        assert!(serialized.contains("0.95"));
        
        // Note: text field is skipped in serialization
        assert!(!serialized.contains("test@example.com"));
    }
}
