use crate::detection::entity::PIIEntity;
use crate::detection::preprocessing::Preprocessor;
use crate::detection::result::{DetectionMetadata, DetectionResult};
use crate::detection::types::PIIType;
use crate::model::inference::{ModelInference, RawEntity};
use anyhow::{Context, Result};
use std::time::Instant;

/// Main detection engine that coordinates model inference and result processing
pub struct DetectionEngine {
    model: ModelInference,
    preprocessor: Preprocessor,
    confidence_threshold: f64,
}

impl DetectionEngine {
    /// Create a new detection engine
    pub fn new(model: ModelInference, confidence_threshold: f64) -> Result<Self> {
        if confidence_threshold < 0.0 || confidence_threshold > 1.0 {
            return Err(anyhow::anyhow!(
                "Confidence threshold must be between 0.0 and 1.0"
            ));
        }

        Ok(Self {
            model,
            preprocessor: Preprocessor::new(),
            confidence_threshold,
        })
    }

    /// Detect PII in the given text
    pub async fn detect(&self, text: &str) -> Result<DetectionResult> {
        let start_time = Instant::now();
        
        // Preprocess the text
        let preprocessed = self.preprocessor.preprocess(text);
        
        // Run model inference
        let raw_entities = self
            .model
            .infer(&preprocessed)
            .await
            .context("Model inference failed")?;
        
        // Convert raw entities to PII entities
        let entities = self.convert_to_pii_entities(raw_entities, text)?;
        
        // Filter by confidence threshold
        let filtered_entities = self.filter_by_confidence(entities);
        
        // Calculate processing time
        let processing_time = start_time.elapsed();
        
        // Create metadata
        let metadata = DetectionMetadata::new(
            self.model.version(),
            text.len(),
            processing_time,
        );
        
        // Create and return detection result
        Ok(DetectionResult::new(filtered_entities, metadata))
    }

    /// Convert raw model output to PII entities
    fn convert_to_pii_entities(&self, raw: Vec<RawEntity>, original_text: &str) -> Result<Vec<PIIEntity>> {
        let mut entities = Vec::new();
        
        for raw_entity in raw {
            let pii_type = PIIType::from_str(&raw_entity.label)
                .ok_or_else(|| anyhow::anyhow!("Unknown PII type: {}", raw_entity.label))?;
            
            // Validate byte offsets
            if raw_entity.start >= original_text.len() as usize || raw_entity.end > original_text.len() as usize {
                continue;
            }
            
            let text = original_text[raw_entity.start..raw_entity.end].to_string();
            
            let entity = PIIEntity::new(
                pii_type,
                raw_entity.start,
                raw_entity.end,
                raw_entity.confidence,
                text,
            );
            
            // Validate entity structure
            if let Err(e) = entity.validate() {
                tracing::warn!("Invalid entity skipped: {}", e);
                continue;
            }
            
            entities.push(entity);
        }
        
        Ok(entities)
    }

    /// Filter entities by confidence threshold
    pub fn filter_by_confidence(&self, entities: Vec<PIIEntity>) -> Vec<PIIEntity> {
        entities
            .into_iter()
            .filter(|e| e.confidence >= self.confidence_threshold)
            .collect()
    }

    /// Set a new confidence threshold
    pub fn set_confidence_threshold(&mut self, threshold: f64) -> Result<()> {
        if threshold < 0.0 || threshold > 1.0 {
            return Err(anyhow::anyhow!(
                "Confidence threshold must be between 0.0 and 1.0"
            ));
        }
        self.confidence_threshold = threshold;
        Ok(())
    }

    /// Get the current confidence threshold
    pub fn confidence_threshold(&self) -> f64 {
        self.confidence_threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    async fn test_filter_by_confidence() {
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
}
