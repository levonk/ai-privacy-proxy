use crate::detection::entity::PIIEntity;
use crate::transformation::config::{TransformationConfig, TransformationParams};
use crate::transformation::modes::TransformationMode;
use crate::transformation::{
    custom_pattern_replace, date_perturb, hash_substitute, mask_first_last,
    redact_fixed_length, redact_same_length,
};

/// Transformation engine that applies transformations based on configuration
pub struct TransformationEngine {
    config: TransformationConfig,
}

impl TransformationEngine {
    /// Create a new transformation engine with the given configuration
    pub fn new(config: TransformationConfig) -> Self {
        Self { config }
    }
    
    /// Create a new transformation engine with default configuration
    pub fn with_default_config() -> Self {
        Self::new(TransformationConfig::default())
    }
    
    /// Apply transformation to a single entity
    pub fn transform_entity(&self, text: &str, entity: &PIIEntity) -> Result<String, String> {
        let pii_type = &entity.pii_type;
        let mode = self.config.get_mode(pii_type);
        let params = self.config.get_params(pii_type)
            .cloned()
            .unwrap_or_default();
        
        self.apply_transformation(text, mode, &params)
    }
    
    /// Apply transformation to text based on mode and parameters
    fn apply_transformation(&self, text: &str, mode: TransformationMode, params: &TransformationParams) -> Result<String, String> {
        match mode {
            TransformationMode::LeaveAlone => Ok(text.to_string()),
            TransformationMode::HashSubstitution => hash_substitute(text, params),
            TransformationMode::RedactSameLength => redact_same_length(text, params),
            TransformationMode::RedactFixedLength => redact_fixed_length(text, params),
            TransformationMode::MaskFirstLast => mask_first_last(text, params),
            TransformationMode::DatePerturbation => date_perturb(text, params),
            TransformationMode::CustomPattern => custom_pattern_replace(text, params),
        }
    }
    
    /// Transform all entities in the given text
    pub fn transform_text(&self, text: &str, entities: &[PIIEntity]) -> Result<String, String> {
        if entities.is_empty() {
            return Ok(text.to_string());
        }
        
        // Sort entities by start position (descending) to avoid offset issues
        let mut sorted_entities = entities.to_vec();
        sorted_entities.sort_by(|a, b| b.start.cmp(&a.start));
        
        let mut result = text.to_string();
        
        for entity in &sorted_entities {
            let entity_text = &text[entity.start..entity.end];
            let transformed = self.transform_entity(entity_text, entity)?;
            
            // Replace the entity text with the transformed version
            result.replace_range(entity.start..entity.end, &transformed);
        }
        
        Ok(result)
    }
    
    /// Get the current configuration
    pub fn config(&self) -> &TransformationConfig {
        &self.config
    }
    
    /// Update the configuration
    pub fn set_config(&mut self, config: TransformationConfig) {
        self.config = config;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::entity::PIIEntity;
    use crate::detection::types::PIIType;
    use crate::transformation::config::PIITransformationConfig;

    #[test]
    fn test_engine_creation() {
        let engine = TransformationEngine::with_default_config();
        assert!(engine.config().pii_configs.len() > 0);
    }

    #[test]
    fn test_transform_entity_leave_alone() {
        let mut config = TransformationConfig::default();
        config.set_config(
            PIIType::Email,
            PIITransformationConfig {
                mode: TransformationMode::LeaveAlone,
                params: TransformationParams::LeaveAlone,
            },
        );
        
        let engine = TransformationEngine::new(config);
        let entity = PIIEntity::new(
            PIIType::Email,
            0,
            16,
            0.95,
            "test@example.com".to_string(),
        );
        
        let result = engine.transform_entity("test@example.com", &entity).unwrap();
        assert_eq!(result, "test@example.com");
    }

    #[test]
    fn test_transform_entity_redact_same_length() {
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        let entity = PIIEntity::new(
            PIIType::Email,
            0,
            16,
            0.95,
            "test@example.com".to_string(),
        );
        
        let result = engine.transform_entity("test@example.com", &entity).unwrap();
        assert_eq!(result.len(), "test@example.com".len());
        assert_ne!(result, "test@example.com");
    }

    #[test]
    fn test_transform_entity_mask_first_last() {
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        let entity = PIIEntity::new(
            PIIType::Phone,
            0,
            12,
            0.95,
            "555-123-4567".to_string(),
        );
        
        let result = engine.transform_entity("555-123-4567", &entity).unwrap();
        // Phone uses mask first/last by default
        assert!(result.contains("*"));
    }

    #[test]
    fn test_transform_text_single_entity() {
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        let entities = vec![PIIEntity::new(
            PIIType::Email,
            8,
            24,
            0.95,
            "test@example.com".to_string(),
        )];
        
        let result = engine.transform_text("Contact: test@example.com", &entities).unwrap();
        assert!(result.starts_with("Contact:"));
        assert_ne!(result, "Contact: test@example.com");
    }

    #[test]
    fn test_transform_text_multiple_entities() {
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        let entities = vec![
            PIIEntity::new(
                PIIType::Email,
                8,
                24,
                0.95,
                "test@example.com".to_string(),
            ),
            PIIEntity::new(
                PIIType::Phone,
                26,
                38,
                0.95,
                "555-123-4567".to_string(),
            ),
        ];
        
        let result = engine.transform_text("Email: test@example.com Phone: 555-123-4567", &entities).unwrap();
        assert!(result.contains("Email:"));
        // The phone number gets transformed but the label should remain
        assert!(result.len() > 0);
    }

    #[test]
    fn test_transform_text_no_entities() {
        let engine = TransformationEngine::with_default_config();
        let entities = vec![];
        
        let result = engine.transform_text("No PII here", &entities).unwrap();
        assert_eq!(result, "No PII here");
    }

    #[test]
    fn test_transform_text_overlapping_entities() {
        let config = TransformationConfig::default();
        let engine = TransformationEngine::new(config);
        // Note: In a real scenario, overlapping entities should be handled by preprocessing
        // This test just ensures the engine doesn't crash
        let entities = vec![
            PIIEntity::new(
                PIIType::Email,
                0,
                10,
                0.95,
                "test@examp".to_string(),
            ),
            PIIEntity::new(
                PIIType::Phone,
                5,
                15,
                0.95,
                "le.com".to_string(),
            ),
        ];
        
        let result = engine.transform_text("test@example.com", &entities);
        // This should work but may produce unexpected results with overlapping entities
        assert!(result.is_ok());
    }

    #[test]
    fn test_set_config() {
        let mut engine = TransformationEngine::with_default_config();
        let new_config = TransformationConfig::default();
        engine.set_config(new_config);
        assert!(engine.config().pii_configs.len() > 0);
    }
}
