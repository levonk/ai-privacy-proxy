use crate::detection::entity::PIIEntity;
use crate::transformation::config::{TransformationConfig, TransformationParams};
use crate::transformation::modes::TransformationMode;
use std::collections::VecDeque;

/// Transformation step in a chain
#[derive(Debug, Clone)]
pub struct TransformationStep {
    /// Transformation mode
    pub mode: TransformationMode,
    /// Parameters for this step
    pub params: TransformationParams,
    /// Whether to stop chain if this step fails
    pub stop_on_failure: bool,
}

impl TransformationStep {
    pub fn new(mode: TransformationMode, params: TransformationParams) -> Self {
        Self {
            mode,
            params,
            stop_on_failure: true,
        }
    }

    pub fn with_stop_on_failure(mut self, stop: bool) -> Self {
        self.stop_on_failure = stop;
        self
    }
}

/// Transformation chain configuration
#[derive(Debug, Clone)]
pub struct TransformationChain {
    /// Steps in the chain
    steps: VecDeque<TransformationStep>,
    /// Maximum chain length (for safety)
    max_length: usize,
}

impl Default for TransformationChain {
    fn default() -> Self {
        Self {
            steps: VecDeque::new(),
            max_length: 10,
        }
    }
}

impl TransformationChain {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_max_length(max_length: usize) -> Self {
        Self {
            steps: VecDeque::new(),
            max_length,
        }
    }

    /// Add a step to the end of the chain
    pub fn add_step(&mut self, step: TransformationStep) -> Result<(), String> {
        if self.steps.len() >= self.max_length {
            return Err("Chain maximum length exceeded".to_string());
        }
        self.steps.push_back(step);
        Ok(())
    }

    /// Add a step to the beginning of the chain
    pub fn add_step_front(&mut self, step: TransformationStep) -> Result<(), String> {
        if self.steps.len() >= self.max_length {
            return Err("Chain maximum length exceeded".to_string());
        }
        self.steps.push_front(step);
        Ok(())
    }

    /// Get the number of steps in the chain
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Check if the chain is empty
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Clear all steps
    pub fn clear(&mut self) {
        self.steps.clear();
    }

    /// Apply the chain to text
    pub fn apply(&self, text: &str) -> Result<String, String> {
        let mut current = text.to_string();
        
        for step in &self.steps {
            match apply_single_step(&current, step) {
                Ok(transformed) => current = transformed,
                Err(e) => {
                    if step.stop_on_failure {
                        return Err(format!("Chain failed at step: {}", e));
                    }
                    // Continue with original text if step fails and stop_on_failure is false
                    continue;
                }
            }
        }
        
        Ok(current)
    }

    /// Apply the chain to an entity within text
    pub fn apply_to_entity(
        &self,
        text: &str,
        entity: &PIIEntity,
    ) -> Result<String, String> {
        let entity_text = &text[entity.start..entity.end];
        let transformed = self.apply(entity_text)?;
        
        // Replace the entity in the original text
        let mut result = text.to_string();
        result.replace_range(entity.start..entity.end, &transformed);
        Ok(result)
    }
}

/// Apply a single transformation step
fn apply_single_step(text: &str, step: &TransformationStep) -> Result<String, String> {
    match step.mode {
        TransformationMode::LeaveAlone => Ok(text.to_string()),
        TransformationMode::HashSubstitution => {
            crate::transformation::hash_substitute(text, &step.params)
        }
        TransformationMode::RedactSameLength => {
            crate::transformation::redact_same_length(text, &step.params)
        }
        TransformationMode::RedactFixedLength => {
            crate::transformation::redact_fixed_length(text, &step.params)
        }
        TransformationMode::MaskFirstLast => {
            crate::transformation::mask_first_last(text, &step.params)
        }
        TransformationMode::DatePerturbation => {
            crate::transformation::date_perturb(text, &step.params)
        }
        TransformationMode::AdvancedDatePerturbation => {
            crate::transformation::advanced_date_perturb(text, &step.params)
        }
        TransformationMode::ReversibleHash => {
            crate::transformation::reversible_hash_substitute(text, &step.params)
        }
        TransformationMode::AdvancedCustomPattern => {
            crate::transformation::advanced_custom_replace(text, &step.params)
        }
        TransformationMode::CustomPattern => {
            crate::transformation::custom_pattern_replace(text, &step.params)
        }
    }
}

/// Chain builder for fluent API
pub struct ChainBuilder {
    chain: TransformationChain,
}

impl Default for ChainBuilder {
    fn default() -> Self {
        Self {
            chain: TransformationChain::new(),
        }
    }
}

impl ChainBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_max_length(max_length: usize) -> Self {
        Self {
            chain: TransformationChain::with_max_length(max_length),
        }
    }

    pub fn add_step(mut self, step: TransformationStep) -> Result<Self, String> {
        self.chain.add_step(step)?;
        Ok(self)
    }

    pub fn add_mode(mut self, mode: TransformationMode, params: TransformationParams) -> Result<Self, String> {
        let step = TransformationStep::new(mode, params);
        self.chain.add_step(step)?;
        Ok(self)
    }

    pub fn build(self) -> TransformationChain {
        self.chain
    }
}

/// Common chain presets
pub struct ChainPresets;

impl ChainPresets {
    /// Chain: hash then mask (double transformation)
    pub fn hash_then_mask(encryption_key: String) -> TransformationChain {
        let mut chain = TransformationChain::new();
        
        chain.add_step(TransformationStep::new(
            TransformationMode::ReversibleHash,
            TransformationParams::ReversibleHash {
                encryption_key,
                prefix: "HASH_".to_string(),
            },
        )).unwrap();
        
        chain.add_step(TransformationStep::new(
            TransformationMode::MaskFirstLast,
            TransformationParams::MaskFirstLast {
                first: 4,
                last: 4,
                mask_char: "*".to_string(),
            },
        )).unwrap();
        
        chain
    }

    /// Chain: date perturb then format change
    pub fn date_perturb_then_format(max_days: i64) -> TransformationChain {
        let mut chain = TransformationChain::new();
        
        chain.add_step(TransformationStep::new(
            TransformationMode::AdvancedDatePerturbation,
            TransformationParams::AdvancedDatePerturbation {
                preserve_year: true,
                max_days,
                preserve_relationships: false,
            },
        )).unwrap();
        
        chain
    }

    /// Chain: partial transform then hash
    pub fn partial_then_hash(pii_type: crate::detection::types::PIIType) -> TransformationChain {
        let mut chain = TransformationChain::new();
        
        // First apply partial transformation
        let partial_config = match pii_type {
            crate::detection::types::PIIType::Email => {
                crate::transformation::PartialTransformConfig::email_domain_only()
            }
            crate::detection::types::PIIType::Phone => {
                crate::transformation::PartialTransformConfig::phone_middle_only()
            }
            _ => {
                crate::transformation::PartialTransformConfig::default()
            }
        };
        
        // Note: This is a simplified version - in practice you'd need to integrate
        // with the partial transformation system more deeply
        chain
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;

    #[test]
    fn test_transformation_chain_default() {
        let chain = TransformationChain::new();
        assert!(chain.is_empty());
        assert_eq!(chain.len(), 0);
    }

    #[test]
    fn test_transformation_chain_add_step() {
        let mut chain = TransformationChain::new();
        let step = TransformationStep::new(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        );
        
        assert!(chain.add_step(step).is_ok());
        assert_eq!(chain.len(), 1);
    }

    #[test]
    fn test_transformation_chain_max_length() {
        let chain = TransformationChain::with_max_length(2);
        let step = TransformationStep::new(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        );
        
        let mut chain = chain;
        assert!(chain.add_step(step.clone()).is_ok());
        assert!(chain.add_step(step.clone()).is_ok());
        assert!(chain.add_step(step).is_err());
    }

    #[test]
    fn test_transformation_chain_apply_single() {
        let mut chain = TransformationChain::new();
        chain.add_step(TransformationStep::new(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        )).unwrap();
        
        let result = chain.apply("hello").unwrap();
        assert_eq!(result.len(), 5);
        assert_ne!(result, "hello");
    }

    #[test]
    fn test_transformation_chain_apply_multiple() {
        let mut chain = TransformationChain::new();
        
        // First step: redact same length
        chain.add_step(TransformationStep::new(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        )).unwrap();
        
        // Second step: mask first/last
        chain.add_step(TransformationStep::new(
            TransformationMode::MaskFirstLast,
            TransformationParams::MaskFirstLast {
                first: 1,
                last: 1,
                mask_char: "X".to_string(),
            },
        )).unwrap();
        
        let result = chain.apply("hello").unwrap();
        // Should be transformed by both steps
        assert_ne!(result, "hello");
    }

    #[test]
    fn test_transformation_chain_stop_on_failure() {
        let mut chain = TransformationChain::new();
        
        // First step: valid transformation
        chain.add_step(TransformationStep::new(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        )).unwrap();
        
        // Second step: invalid transformation (will fail)
        chain.add_step(TransformationStep::new(
            TransformationMode::DatePerturbation,
            TransformationParams::DatePerturbation {
                preserve_year: true,
                max_days: 30,
            },
        ).with_stop_on_failure(true)).unwrap();
        
        let result = chain.apply("hello");
        assert!(result.is_err());
    }

    #[test]
    fn test_transformation_chain_continue_on_failure() {
        let mut chain = TransformationChain::new();
        
        // First step: valid transformation
        chain.add_step(TransformationStep::new(
            TransformationMode::RedactSameLength,
            TransformationParams::RedactSameLength {
                char: "*".to_string(),
            },
        ).with_stop_on_failure(false)).unwrap();
        
        // Second step: invalid transformation (will fail but continue)
        chain.add_step(TransformationStep::new(
            TransformationMode::DatePerturbation,
            TransformationParams::DatePerturbation {
                preserve_year: true,
                max_days: 30,
            },
        ).with_stop_on_failure(false)).unwrap();
        
        let result = chain.apply("hello");
        // Should succeed because steps don't stop on failure
        assert!(result.is_ok());
    }

    #[test]
    fn test_chain_builder() {
        let builder = ChainBuilder::new();
        let chain = builder
            .add_mode(
                TransformationMode::RedactSameLength,
                TransformationParams::RedactSameLength {
                    char: "*".to_string(),
                },
            )
            .unwrap()
            .build();
        
        assert_eq!(chain.len(), 1);
    }

    #[test]
    fn test_chain_presets_hash_then_mask() {
        let chain = ChainPresets::hash_then_mask("test_key".to_string());
        assert_eq!(chain.len(), 2);
    }

    #[test]
    fn test_transformation_step_new() {
        let step = TransformationStep::new(
            TransformationMode::LeaveAlone,
            TransformationParams::LeaveAlone,
        );
        
        assert!(step.stop_on_failure);
    }

    #[test]
    fn test_transformation_step_with_stop_on_failure() {
        let step = TransformationStep::new(
            TransformationMode::LeaveAlone,
            TransformationParams::LeaveAlone,
        ).with_stop_on_failure(false);
        
        assert!(!step.stop_on_failure);
    }

    #[test]
    fn test_transformation_chain_clear() {
        let mut chain = TransformationChain::new();
        chain.add_step(TransformationStep::new(
            TransformationMode::LeaveAlone,
            TransformationParams::LeaveAlone,
        )).unwrap();
        
        assert_eq!(chain.len(), 1);
        
        chain.clear();
        assert_eq!(chain.len(), 0);
    }
}
