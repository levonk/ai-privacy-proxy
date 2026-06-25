use crate::detection::entity::PIIEntity;
use crate::detection::result::{DetectionMetadata, DetectionResult};
use crate::model::inference::{ModelInference, RawEntity};
use anyhow::Result;
use rayon::prelude::*;
use std::sync::Arc;
use std::time::Instant;
use tracing::{debug, info};

/// Optimized detection engine with parallel processing capabilities
pub struct OptimizedDetectionEngine {
    model: Arc<ModelInference>,
    confidence_threshold: f64,
    enable_parallel: bool,
    chunk_size: usize,
}

impl OptimizedDetectionEngine {
    /// Create a new optimized detection engine
    pub fn new(model: ModelInference, confidence_threshold: f64) -> Result<Self> {
        if confidence_threshold < 0.0 || confidence_threshold > 1.0 {
            return Err(anyhow::anyhow!(
                "Confidence threshold must be between 0.0 and 1.0"
            ));
        }

        Ok(Self {
            model: Arc::new(model),
            confidence_threshold,
            enable_parallel: true,
            chunk_size: 1000, // Process 1000 characters per chunk
        })
    }

    /// Enable or disable parallel processing
    pub fn set_parallel(&mut self, enable: bool) {
        self.enable_parallel = enable;
        info!("Parallel processing {}", if enable { "enabled" } else { "disabled" });
    }

    /// Set the chunk size for parallel processing
    pub fn set_chunk_size(&mut self, chunk_size: usize) {
        self.chunk_size = chunk_size;
        debug!("Chunk size set to {}", chunk_size);
    }

    /// Detect PII in the given text with optimization
    pub async fn detect(&self, text: &str) -> Result<DetectionResult> {
        let start_time = Instant::now();

        let entities = if self.enable_parallel && text.len() > self.chunk_size {
            self.detect_parallel(text)?
        } else {
            self.detect_sequential(text)?
        };

        let processing_time = start_time.elapsed();

        let metadata = DetectionMetadata::new(
            self.model.version(),
            text.len(),
            processing_time,
        );

        Ok(DetectionResult::new(entities, metadata))
    }

    /// Sequential detection for small texts
    fn detect_sequential(&self, text: &str) -> Result<Vec<PIIEntity>> {
        debug!("Using sequential detection for text of length {}", text.len());

        let raw_entities = self.model.detect_pii(text)?;
        let entities = self.convert_to_pii_entities(raw_entities, text)?;
        let filtered = self.filter_by_confidence(entities);

        Ok(filtered)
    }

    /// Parallel detection for large texts
    fn detect_parallel(&self, text: &str) -> Result<Vec<PIIEntity>> {
        debug!("Using parallel detection for text of length {}", text.len());

        let chunks: Vec<&str> = text
            .as_bytes()
            .par_chunks(self.chunk_size)
            .map(|chunk| std::str::from_utf8(chunk).unwrap_or(""))
            .collect();

        let results: Vec<Vec<PIIEntity>> = chunks
            .par_iter()
            .enumerate()
            .map(|(i, chunk)| {
                let offset = i * self.chunk_size;
                self.detect_chunk(chunk, offset)
            })
            .collect();

        let mut all_entities = Vec::new();
        for chunk_entities in results {
            all_entities.extend(chunk_entities);
        }

        // Filter by confidence threshold
        let filtered = self.filter_by_confidence(all_entities);

        debug!("Parallel detection completed with {} entities", filtered.len());
        Ok(filtered)
    }

    /// Detect PII in a single chunk
    fn detect_chunk(&self, chunk: &str, offset: usize) -> Vec<PIIEntity> {
        let raw_entities = match self.model.detect_pii(chunk) {
            Ok(entities) => entities,
            Err(e) => {
                tracing::warn!("Chunk detection failed: {}", e);
                return Vec::new();
            }
        };

        let entities = match self.convert_to_pii_entities(raw_entities, chunk) {
            Ok(entities) => entities,
            Err(e) => {
                tracing::warn!("Chunk entity conversion failed: {}", e);
                return Vec::new();
            }
        };

        // Adjust offsets based on chunk position
        entities
            .into_iter()
            .map(|mut entity| {
                entity.start += offset;
                entity.end += offset;
                entity
            })
            .collect()
    }

    /// Convert raw model output to PII entities
    fn convert_to_pii_entities(&self, raw: Vec<crate::model::inference::PIIDetection>, original_text: &str) -> Result<Vec<PIIEntity>> {
        let mut entities = Vec::new();

        for raw_entity in raw {
            let pii_type = crate::detection::types::PIIType::from_str(&raw_entity.pii_type)
                .ok_or_else(|| anyhow::anyhow!("Unknown PII type: {}", raw_entity.pii_type))?;

            // Validate byte offsets
            if raw_entity.start >= original_text.len() || raw_entity.end > original_text.len() {
                continue;
            }

            let text = original_text[raw_entity.start..raw_entity.end].to_string();

            let entity = PIIEntity::new(
                pii_type,
                raw_entity.start,
                raw_entity.end,
                raw_entity.confidence as f64,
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
    fn filter_by_confidence(&self, entities: Vec<PIIEntity>) -> Vec<PIIEntity> {
        entities
            .into_par_iter()
            .filter(|e| e.confidence >= self.confidence_threshold)
            .collect()
    }

    /// Batch detection for multiple texts
    pub fn detect_batch(&self, texts: &[String]) -> Result<Vec<DetectionResult>> {
        info!("Running batch detection on {} texts", texts.len());

        let results: Vec<Result<DetectionResult>> = texts
            .par_iter()
            .map(|text| {
                let start_time = Instant::now();
                let entities = self.detect_sequential(text)?;
                let processing_time = start_time.elapsed();

                let metadata = DetectionMetadata::new(
                    self.model.version(),
                    text.len(),
                    processing_time,
                );

                Ok(DetectionResult::new(entities, metadata))
            })
            .collect();

        results.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimized_engine_creation() {
        let model = ModelInference::new(512);
        let engine = OptimizedDetectionEngine::new(model, 0.8).unwrap();
        assert_eq!(engine.confidence_threshold, 0.8);
        assert!(engine.enable_parallel);
    }

    #[test]
    fn test_set_parallel() {
        let model = ModelInference::new(512);
        let mut engine = OptimizedDetectionEngine::new(model, 0.8).unwrap();
        
        engine.set_parallel(false);
        assert!(!engine.enable_parallel);
        
        engine.set_parallel(true);
        assert!(engine.enable_parallel);
    }

    #[test]
    fn test_set_chunk_size() {
        let model = ModelInference::new(512);
        let mut engine = OptimizedDetectionEngine::new(model, 0.8).unwrap();
        
        engine.set_chunk_size(500);
        assert_eq!(engine.chunk_size, 500);
    }

    #[tokio::test]
    async fn test_detect_empty_text() {
        let model = ModelInference::new(512);
        let engine = OptimizedDetectionEngine::new(model, 0.8).unwrap();
        
        let result = engine.detect("").await.unwrap();
        assert_eq!(result.entity_count(), 0);
        assert!(!result.has_pii());
    }

    #[tokio::test]
    async fn test_detect_sequential_small_text() {
        let model = ModelInference::new(512);
        let mut engine = OptimizedDetectionEngine::new(model, 0.8).unwrap();
        engine.set_chunk_size(100); // Small chunk size
        
        let text = "Hello world";
        let result = engine.detect(text).await.unwrap();
        // Stub returns empty, so we just verify it doesn't crash
        assert_eq!(result.entity_count(), 0);
    }
}
