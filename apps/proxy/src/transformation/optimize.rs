use crate::detection::entity::PIIEntity;
use crate::transformation::config::{TransformationConfig, TransformationParams};
use crate::transformation::modes::TransformationMode;
use crate::transformation::{
    custom_pattern_replace, date_perturb, hash_substitute, mask_first_last,
    redact_fixed_length, redact_same_length,
};
use rayon::prelude::*;
use std::sync::Arc;
use tracing::{debug, info};

/// Optimized transformation engine with efficient text manipulation
pub struct OptimizedTransformationEngine {
    config: Arc<TransformationConfig>,
    enable_parallel: bool,
    min_batch_size: usize,
}

impl OptimizedTransformationEngine {
    /// Create a new optimized transformation engine
    pub fn new(config: TransformationConfig) -> Self {
        Self {
            config: Arc::new(config),
            enable_parallel: true,
            min_batch_size: 10, // Use parallel processing for 10+ entities
        }
    }

    /// Create with default configuration
    pub fn with_default_config() -> Self {
        Self::new(TransformationConfig::default())
    }

    /// Enable or disable parallel processing
    pub fn set_parallel(&mut self, enable: bool) {
        self.enable_parallel = enable;
        info!("Parallel transformation {}", if enable { "enabled" } else { "disabled" });
    }

    /// Set the minimum batch size for parallel processing
    pub fn set_min_batch_size(&mut self, size: usize) {
        self.min_batch_size = size;
        debug!("Min batch size set to {}", size);
    }

    /// Apply transformation to a single entity (optimized)
    pub fn transform_entity(&self, text: &str, entity: &PIIEntity) -> Result<String, String> {
        let pii_type = &entity.pii_type;
        let mode = self.config.get_mode(pii_type);
        let params = self.config.get_params(pii_type)
            .cloned()
            .unwrap_or_default();

        self.apply_transformation_optimized(text, mode, &params)
    }

    /// Optimized transformation application with early returns for simple cases
    fn apply_transformation_optimized(
        &self,
        text: &str,
        mode: TransformationMode,
        params: &TransformationParams,
    ) -> Result<String, String> {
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

    /// Transform all entities in the given text with optimization
    pub fn transform_text(&self, text: &str, entities: &[PIIEntity]) -> Result<String, String> {
        if entities.is_empty() {
            return Ok(text.to_string());
        }

        if self.enable_parallel && entities.len() >= self.min_batch_size {
            self.transform_text_parallel(text, entities)
        } else {
            self.transform_text_sequential(text, entities)
        }
    }

    /// Sequential transformation for small batches
    fn transform_text_sequential(&self, text: &str, entities: &[PIIEntity]) -> Result<String, String> {
        debug!("Using sequential transformation for {} entities", entities.len());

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

    /// Parallel transformation for large batches
    fn transform_text_parallel(&self, text: &str, entities: &[PIIEntity]) -> Result<String, String> {
        debug!("Using parallel transformation for {} entities", entities.len());

        // Sort entities by start position (descending) to avoid offset issues
        let mut sorted_entities: Vec<_> = entities.to_vec();
        sorted_entities.sort_by(|a, b| b.start.cmp(&a.start));

        // Transform entities in parallel
        let transformations: Vec<(usize, usize, String)> = sorted_entities
            .par_iter()
            .map(|entity| {
                let entity_text = &text[entity.start..entity.end];
                let transformed = self.transform_entity(entity_text, entity)
                    .unwrap_or_else(|_| entity_text.to_string());
                (entity.start, entity.end, transformed)
            })
            .collect();

        // Apply transformations sequentially to maintain correct order
        let mut result = text.to_string();
        for (start, end, transformed) in transformations {
            result.replace_range(start..end, &transformed);
        }

        debug!("Parallel transformation completed");
        Ok(result)
    }

    /// Batch transformation for multiple texts
    pub fn transform_batch(&self, texts: &[String], entities_list: &[Vec<PIIEntity>]) -> Result<Vec<String>, String> {
        if texts.len() != entities_list.len() {
            return Err("Texts and entities list must have the same length".to_string());
        }

        info!("Running batch transformation on {} texts", texts.len());

        let results: Vec<Result<String, String>> = texts
            .par_iter()
            .zip(entities_list.par_iter())
            .map(|(text, entities)| self.transform_text(text, entities))
            .collect();

        results.into_iter().collect()
    }

    /// Get the current configuration
    pub fn config(&self) -> &TransformationConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: TransformationConfig) {
        self.config = Arc::new(config);
    }
}

impl Default for OptimizedTransformationEngine {
    fn default() -> Self {
        Self::with_default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::entity::PIIEntity;
    use crate::detection::types::PIIType;
    use crate::transformation::config::PIITransformationConfig;

    #[test]
    fn test_optimized_engine_creation() {
        let engine = OptimizedTransformationEngine::with_default_config();
        assert!(engine.config.pii_configs.len() > 0);
        assert!(engine.enable_parallel);
    }

    #[test]
    fn test_set_parallel() {
        let mut engine = OptimizedTransformationEngine::with_default_config();
        engine.set_parallel(false);
        assert!(!engine.enable_parallel);
    }

    #[test]
    fn test_set_min_batch_size() {
        let mut engine = OptimizedTransformationEngine::with_default_config();
        engine.set_min_batch_size(20);
        assert_eq!(engine.min_batch_size, 20);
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

        let engine = OptimizedTransformationEngine::new(config);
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
    fn test_transform_text_sequential() {
        let mut engine = OptimizedTransformationEngine::with_default_config();
        engine.set_parallel(false);
        engine.set_min_batch_size(5);

        let entities = vec![PIIEntity::new(
            PIIType::Email,
            8,
            24,
            0.95,
            "test@example.com".to_string(),
        )];

        let result = engine.transform_text("Contact: test@example.com", &entities).unwrap();
        assert!(result.starts_with("Contact:"));
    }

    #[test]
    fn test_transform_text_parallel() {
        let mut engine = OptimizedTransformationEngine::with_default_config();
        engine.set_min_batch_size(5);

        // Create a simple test with valid entity positions
        let text = "Email: test@example.com test2@example.com test3@example.com test4@example.com test5@example.com";
        let entities = vec![
            PIIEntity::new(PIIType::Email, 7, 23, 0.95, "test@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 24, 41, 0.95, "test2@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 42, 59, 0.95, "test3@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 60, 77, 0.95, "test4@example.com".to_string()),
            PIIEntity::new(PIIType::Email, 78, 95, 0.95, "test5@example.com".to_string()),
        ];

        let result = engine.transform_text(text, &entities).unwrap();
        assert!(result.len() > 0);
    }

    #[test]
    fn test_transform_text_no_entities() {
        let engine = OptimizedTransformationEngine::with_default_config();
        let entities = vec![];

        let result = engine.transform_text("No PII here", &entities).unwrap();
        assert_eq!(result, "No PII here");
    }

    #[test]
    fn test_transform_batch() {
        let engine = OptimizedTransformationEngine::with_default_config();

        let texts = vec![
            "Email: test@example.com".to_string(),
            "Phone: 555-123-4567".to_string(),
        ];

        let entities_list = vec![
            vec![PIIEntity::new(
                PIIType::Email,
                7,
                23,
                0.95,
                "test@example.com".to_string(),
            )],
            vec![PIIEntity::new(
                PIIType::Phone,
                7,
                19,
                0.95,
                "555-123-4567".to_string(),
            )],
        ];

        let results = engine.transform_batch(&texts, &entities_list).unwrap();
        assert_eq!(results.len(), 2);
    }
}
