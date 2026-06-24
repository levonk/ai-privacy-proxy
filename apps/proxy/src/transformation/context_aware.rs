use crate::detection::entity::PIIEntity;
use crate::transformation::config::{TransformationConfig, TransformationParams};
use crate::transformation::modes::TransformationMode;
use std::collections::HashMap;

/// Context types for PII detection
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ContextType {
    /// Medical/healthcare context
    Medical,
    /// Financial context
    Financial,
    /// Legal context
    Legal,
    /// Marketing context
    Marketing,
    /// Personal communication
    Personal,
    /// Business context
    Business,
    /// General/unknown context
    General,
}

/// Context-aware transformation configuration
#[derive(Debug, Clone)]
pub struct ContextAwareConfig {
    /// Default transformation mode
    pub default_mode: TransformationMode,
    /// Context-specific overrides
    pub context_overrides: HashMap<ContextType, TransformationMode>,
}

impl Default for ContextAwareConfig {
    fn default() -> Self {
        let mut context_overrides = HashMap::new();
        
        // Medical context: stricter transformations
        context_overrides.insert(ContextType::Medical, TransformationMode::RedactFixedLength);
        
        // Financial context: reversible hashing for analytics
        context_overrides.insert(ContextType::Financial, TransformationMode::ReversibleHash);
        
        // Legal context: preserve structure
        context_overrides.insert(ContextType::Legal, TransformationMode::MaskFirstLast);
        
        // Marketing context: date perturbation
        context_overrides.insert(ContextType::Marketing, TransformationMode::DatePerturbation);
        
        Self {
            default_mode: TransformationMode::RedactSameLength,
            context_overrides,
        }
    }
}

impl ContextAwareConfig {
    pub fn new(default_mode: TransformationMode) -> Self {
        Self {
            default_mode,
            context_overrides: HashMap::new(),
        }
    }

    /// Add a context-specific override
    pub fn add_override(&mut self, context: ContextType, mode: TransformationMode) {
        self.context_overrides.insert(context, mode);
    }

    /// Get the transformation mode for a given context
    pub fn get_mode_for_context(&self, context: &ContextType) -> TransformationMode {
        self.context_overrides
            .get(context)
            .copied()
            .unwrap_or(self.default_mode)
    }
}

/// Context analyzer for determining the type of context
pub struct ContextAnalyzer {
    /// Keywords that indicate specific contexts
    context_keywords: HashMap<ContextType, Vec<String>>,
}

impl Default for ContextAnalyzer {
    fn default() -> Self {
        let mut context_keywords = HashMap::new();
        
        context_keywords.insert(
            ContextType::Medical,
            vec![
                "doctor".to_string(),
                "hospital".to_string(),
                "patient".to_string(),
                "medical".to_string(),
                "diagnosis".to_string(),
                "treatment".to_string(),
                "prescription".to_string(),
                "clinic".to_string(),
                "health".to_string(),
                "symptom".to_string(),
            ],
        );
        
        context_keywords.insert(
            ContextType::Financial,
            vec![
                "bank".to_string(),
                "account".to_string(),
                "payment".to_string(),
                "credit".to_string(),
                "debit".to_string(),
                "loan".to_string(),
                "investment".to_string(),
                "financial".to_string(),
                "transaction".to_string(),
                "invoice".to_string(),
            ],
        );
        
        context_keywords.insert(
            ContextType::Legal,
            vec![
                "lawyer".to_string(),
                "attorney".to_string(),
                "court".to_string(),
                "legal".to_string(),
                "contract".to_string(),
                "lawsuit".to_string(),
                "litigation".to_string(),
                "judge".to_string(),
                "verdict".to_string(),
                "attorney".to_string(),
            ],
        );
        
        context_keywords.insert(
            ContextType::Marketing,
            vec![
                "campaign".to_string(),
                "promotion".to_string(),
                "advertisement".to_string(),
                "marketing".to_string(),
                "customer".to_string(),
                "sales".to_string(),
                "offer".to_string(),
                "discount".to_string(),
                "brand".to_string(),
                "product".to_string(),
            ],
        );
        
        context_keywords.insert(
            ContextType::Personal,
            vec![
                "family".to_string(),
                "friend".to_string(),
                "personal".to_string(),
                "home".to_string(),
                "private".to_string(),
                "relationship".to_string(),
                "birthday".to_string(),
                "anniversary".to_string(),
                "wedding".to_string(),
                "vacation".to_string(),
            ],
        );
        
        context_keywords.insert(
            ContextType::Business,
            vec![
                "company".to_string(),
                "corporation".to_string(),
                "business".to_string(),
                "enterprise".to_string(),
                "office".to_string(),
                "meeting".to_string(),
                "conference".to_string(),
                "project".to_string(),
                "manager".to_string(),
                "employee".to_string(),
            ],
        );
        
        Self { context_keywords }
    }
}

impl ContextAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Analyze the surrounding text to determine context
    pub fn analyze_context(&self, text: &str, entity: &PIIEntity) -> ContextType {
        // Get surrounding text (200 characters before and after)
        let start = entity.start.saturating_sub(200);
        let end = (entity.end + 200).min(text.len());
        let surrounding = &text[start..end];
        
        let mut context_scores: HashMap<ContextType, usize> = HashMap::new();
        
        // Score each context based on keyword matches
        for (context, keywords) in &self.context_keywords {
            let score = keywords
                .iter()
                .filter(|keyword| surrounding.to_lowercase().contains(keyword.as_str()))
                .count();
            
            if score > 0 {
                context_scores.insert(context.clone(), score);
            }
        }
        
        // Return the context with the highest score, or General if no matches
        context_scores
            .into_iter()
            .max_by_key(|(_, score)| *score)
            .map(|(context, _)| context)
            .unwrap_or(ContextType::General)
    }

    /// Add custom keywords for a context
    pub fn add_keywords(&mut self, context: ContextType, keywords: Vec<String>) {
        self.context_keywords.insert(context, keywords);
    }
}

/// Apply context-aware transformation
pub fn apply_context_aware_transformation(
    text: &str,
    entity: &PIIEntity,
    config: &ContextAwareConfig,
    analyzer: &ContextAnalyzer,
    transformation_config: &TransformationConfig,
) -> Result<String, String> {
    // Determine the context
    let context = analyzer.analyze_context(text, entity);
    
    // Get the appropriate transformation mode
    let mode = config.get_mode_for_context(&context);
    
    // Get the parameters for this mode
    let params = transformation_config
        .get_params(&entity.pii_type)
        .cloned()
        .unwrap_or_default();
    
    // Apply the transformation using the engine
    apply_transformation_with_mode(text, entity, mode, &params)
}

/// Apply transformation with a specific mode
fn apply_transformation_with_mode(
    text: &str,
    entity: &PIIEntity,
    mode: TransformationMode,
    params: &TransformationParams,
) -> Result<String, String> {
    // Extract the entity text
    let entity_text = &text[entity.start..entity.end];
    
    // Apply the appropriate transformation
    match mode {
        TransformationMode::LeaveAlone => Ok(entity_text.to_string()),
        TransformationMode::HashSubstitution => {
            crate::transformation::hash_substitute(entity_text, params)
        }
        TransformationMode::RedactSameLength => {
            crate::transformation::redact_same_length(entity_text, params)
        }
        TransformationMode::RedactFixedLength => {
            crate::transformation::redact_fixed_length(entity_text, params)
        }
        TransformationMode::MaskFirstLast => {
            crate::transformation::mask_first_last(entity_text, params)
        }
        TransformationMode::DatePerturbation => {
            crate::transformation::date_perturb(entity_text, params)
        }
        TransformationMode::AdvancedDatePerturbation => {
            crate::transformation::advanced_date_perturb(entity_text, params)
        }
        TransformationMode::ReversibleHash => {
            crate::transformation::reversible_hash_substitute(entity_text, params)
        }
        TransformationMode::AdvancedCustomPattern => {
            crate::transformation::advanced_custom_replace(entity_text, params)
        }
        TransformationMode::CustomPattern => {
            crate::transformation::custom_pattern_replace(entity_text, params)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;

    #[test]
    fn test_context_aware_config_default() {
        let config = ContextAwareConfig::default();
        assert_eq!(config.default_mode, TransformationMode::RedactSameLength);
        assert!(config.context_overrides.contains_key(&ContextType::Medical));
    }

    #[test]
    fn test_context_aware_config_add_override() {
        let mut config = ContextAwareConfig::new(TransformationMode::LeaveAlone);
        config.add_override(ContextType::Medical, TransformationMode::RedactFixedLength);
        
        assert_eq!(
            config.get_mode_for_context(&ContextType::Medical),
            TransformationMode::RedactFixedLength
        );
        assert_eq!(
            config.get_mode_for_context(&ContextType::Financial),
            TransformationMode::LeaveAlone
        );
    }

    #[test]
    fn test_context_analyzer_medical() {
        let analyzer = ContextAnalyzer::new();
        let text = "The patient John Doe was admitted to the hospital for treatment";
        let entity = PIIEntity::new(PIIType::Other, 11, 19, 0.95, "John Doe".to_string());
        
        let context = analyzer.analyze_context(text, &entity);
        assert_eq!(context, ContextType::Medical);
    }

    #[test]
    fn test_context_analyzer_financial() {
        let analyzer = ContextAnalyzer::new();
        let text = "Please send payment to bank account 123456789 for the invoice";
        let entity = PIIEntity::new(PIIType::Other, 28, 37, 0.95, "123456789".to_string());
        
        let context = analyzer.analyze_context(text, &entity);
        assert_eq!(context, ContextType::Financial);
    }

    #[test]
    fn test_context_analyzer_general() {
        let analyzer = ContextAnalyzer::new();
        let text = "Some random text with no specific context";
        let entity = PIIEntity::new(PIIType::Other, 5, 9, 0.95, "random".to_string());
        
        let context = analyzer.analyze_context(text, &entity);
        assert_eq!(context, ContextType::General);
    }

    #[test]
    fn test_context_analyzer_add_keywords() {
        let mut analyzer = ContextAnalyzer::new();
        analyzer.add_keywords(
            ContextType::Medical,
            vec!["custom_medical_term".to_string()],
        );
        
        let text = "The custom_medical_term appeared in the text";
        let entity = PIIEntity::new(PIIType::Other, 4, 22, 0.95, "custom_medical_term".to_string());
        
        let context = analyzer.analyze_context(text, &entity);
        assert_eq!(context, ContextType::Medical);
    }

    #[test]
    fn test_apply_context_aware_transformation() {
        let config = ContextAwareConfig::default();
        let analyzer = ContextAnalyzer::new();
        let transformation_config = TransformationConfig::default();
        
        let text = "Patient John Doe was admitted";
        let entity = PIIEntity::new(PIIType::Other, 8, 16, 0.95, "John Doe".to_string());
        
        let result = apply_context_aware_transformation(
            text,
            &entity,
            &config,
            &analyzer,
            &transformation_config,
        );
        
        assert!(result.is_ok());
    }
}
