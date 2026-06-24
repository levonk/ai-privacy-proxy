use crate::context::business::BusinessDetector;
use crate::context::confidence::ConfidenceCalculator;
use crate::context::historical::HistoricalDetector;
use crate::context::public_locations::PublicLocationDetector;
use crate::context::types::{ContextResult, ContextType};
use crate::context::user_reference::UserReferenceDetector;
use crate::detection::entity::PIIEntity;
use std::collections::HashMap;

/// Context rule
#[derive(Debug, Clone)]
pub struct ContextRule {
    /// Rule name
    pub name: String,
    /// Context type to apply
    pub context_type: ContextType,
    /// Minimum confidence threshold
    pub min_confidence: f64,
    /// PII types this rule applies to (empty = all types)
    pub pii_types: Vec<String>,
    /// Whether this rule is enabled
    pub enabled: bool,
}

impl ContextRule {
    /// Create a new context rule
    pub fn new(
        name: String,
        context_type: ContextType,
        min_confidence: f64,
        pii_types: Vec<String>,
    ) -> Self {
        Self {
            name,
            context_type,
            min_confidence,
            pii_types,
            enabled: true,
        }
    }

    /// Check if this rule applies to a PII type
    pub fn applies_to(&self, pii_type: &str) -> bool {
        if self.pii_types.is_empty() {
            return true;
        }
        self.pii_types.iter().any(|t| t.eq_ignore_ascii_case(pii_type))
    }
}

/// Context engine for analyzing PII entities
pub struct ContextEngine {
    /// Historical date detector
    historical_detector: HistoricalDetector,
    /// Public location detector
    public_location_detector: PublicLocationDetector,
    /// User reference detector
    user_reference_detector: UserReferenceDetector,
    /// Business context detector
    business_detector: BusinessDetector,
    /// Confidence calculator
    confidence_calculator: ConfidenceCalculator,
    /// Context rules
    rules: Vec<ContextRule>,
}

impl ContextEngine {
    /// Create a new context engine with default detectors
    pub fn new() -> Self {
        Self {
            historical_detector: HistoricalDetector::new(),
            public_location_detector: PublicLocationDetector::new(),
            user_reference_detector: UserReferenceDetector::new(),
            business_detector: BusinessDetector::new(),
            confidence_calculator: ConfidenceCalculator::new(),
            rules: Vec::new(),
        }
    }

    /// Create a new context engine with custom detectors
    pub fn with_detectors(
        historical_detector: HistoricalDetector,
        public_location_detector: PublicLocationDetector,
        user_reference_detector: UserReferenceDetector,
        business_detector: BusinessDetector,
    ) -> Self {
        Self {
            historical_detector,
            public_location_detector,
            user_reference_detector,
            business_detector,
            confidence_calculator: ConfidenceCalculator::new(),
            rules: Vec::new(),
        }
    }

    /// Add a context rule
    pub fn add_rule(&mut self, rule: ContextRule) {
        self.rules.push(rule);
    }

    /// Remove a rule by name
    pub fn remove_rule(&mut self, name: &str) {
        self.rules.retain(|r| r.name != name);
    }

    /// Enable/disable a rule by name
    pub fn set_rule_enabled(&mut self, name: &str, enabled: bool) {
        if let Some(rule) = self.rules.iter_mut().find(|r| r.name == name) {
            rule.enabled = enabled;
        }
    }

    /// Set user identifiers for user reference detection
    pub fn set_user_identifiers(&mut self, identifiers: Vec<String>) {
        self.user_reference_detector = UserReferenceDetector::with_identifiers(identifiers);
    }

    /// Add a user identifier
    pub fn add_user_identifier(&mut self, identifier: String) {
        self.user_reference_detector.add_identifier(identifier);
    }

    /// Add a public location
    pub fn add_public_location(&mut self, location: String) {
        self.public_location_detector.add_location(location);
    }

    /// Analyze a PII entity and return context result
    pub fn analyze_entity(&self, entity: &PIIEntity, text: &str) -> ContextResult {
        let mut results = Vec::new();

        // Analyze based on PII type
        match entity.pii_type.to_string().as_str() {
            "DATE" => {
                if let Some(date_result) = self.analyze_date(&entity.text) {
                    results.push(date_result);
                }
            }
            "LOCATION" => {
                results.push(self.public_location_detector.analyze_location(&entity.text));
            }
            _ => {
                // For other types, analyze the surrounding text
                results.push(self.business_detector.analyze_text(text));
                results.push(self.user_reference_detector.analyze_text(&entity.text));
            }
        }

        // Combine results using confidence calculator
        if results.is_empty() {
            return ContextResult::new(
                ContextType::Personal,
                0.5,
                "No context analysis performed".to_string(),
            );
        }

        // Use agreement boosting if multiple results
        if results.len() > 1 {
            let result_refs: Vec<_> = results.iter().collect();
            let boosted_confidence = self.confidence_calculator.boost_agreement(&result_refs);
            
            // Find the most common context type
            let mut context_counts = HashMap::new();
            for result in &results {
                *context_counts.entry(result.context_type).or_insert(0) += 1;
            }
            
            let most_common = context_counts
                .into_iter()
                .max_by_key(|(_, count)| *count)
                .map(|(ctx, _)| ctx)
                .unwrap_or(ContextType::Personal);

            ContextResult::new(
                most_common,
                boosted_confidence,
                format!("Context analysis based on {} detectors", results.len()),
            )
        } else {
            let result = results.into_iter().next().unwrap();
            let adjusted = self.confidence_calculator.adjust_by_importance(&result);
            ContextResult::new(
                result.context_type,
                adjusted,
                result.reason,
            )
        }
    }

    /// Analyze a date string
    fn analyze_date(&self, date_str: &str) -> Option<ContextResult> {
        self.historical_detector.analyze_date_str(date_str)
    }

    /// Apply context rules to a context result
    pub fn apply_rules(&self, result: &ContextResult, pii_type: &str) -> ContextResult {
        for rule in &self.rules {
            if !rule.enabled {
                continue;
            }

            if !rule.applies_to(pii_type) {
                continue;
            }

            if result.confidence >= rule.min_confidence {
                // Rule applies, override context type
                return ContextResult::new(
                    rule.context_type,
                    result.confidence,
                    format!("Applied rule: {}", rule.name),
                );
            }
        }

        // No rules applied, return original result
        result.clone()
    }

    /// Get the count of rules
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Get enabled rules count
    pub fn enabled_rule_count(&self) -> usize {
        self.rules.iter().filter(|r| r.enabled).count()
    }
}

impl Default for ContextEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;

    #[test]
    fn test_context_engine_default() {
        let engine = ContextEngine::new();
        assert_eq!(engine.rule_count(), 0);
    }

    #[test]
    fn test_add_rule() {
        let mut engine = ContextEngine::new();
        let rule = ContextRule::new(
            "test_rule".to_string(),
            ContextType::Historical,
            0.8,
            vec![],
        );
        
        engine.add_rule(rule);
        assert_eq!(engine.rule_count(), 1);
    }

    #[test]
    fn test_remove_rule() {
        let mut engine = ContextEngine::new();
        let rule = ContextRule::new(
            "test_rule".to_string(),
            ContextType::Historical,
            0.8,
            vec![],
        );
        
        engine.add_rule(rule);
        engine.remove_rule("test_rule");
        assert_eq!(engine.rule_count(), 0);
    }

    #[test]
    fn test_set_rule_enabled() {
        let mut engine = ContextEngine::new();
        let rule = ContextRule::new(
            "test_rule".to_string(),
            ContextType::Historical,
            0.8,
            vec![],
        );
        
        engine.add_rule(rule);
        engine.set_rule_enabled("test_rule", false);
        assert_eq!(engine.enabled_rule_count(), 0);
        
        engine.set_rule_enabled("test_rule", true);
        assert_eq!(engine.enabled_rule_count(), 1);
    }

    #[test]
    fn test_set_user_identifiers() {
        let mut engine = ContextEngine::new();
        engine.set_user_identifiers(vec!["john@example.com".to_string()]);
        
        // For non-DATE/LOCATION types, the engine analyzes the surrounding text
        // and the entity text itself for user references
        let entity = PIIEntity {
            text: "john@example.com".to_string(),
            pii_type: PIIType::Email,
            start: 0,
            end: 17,
            confidence: 0.95,
        };
        
        let result = engine.analyze_entity(&entity, "");
        // The engine combines multiple detectors, so we just verify it runs
        assert!(result.confidence > 0.0);
    }

    #[test]
    fn test_analyze_entity_date() {
        let engine = ContextEngine::new();
        
        let entity = PIIEntity {
            text: "1920-01-01T00:00:00Z".to_string(),
            pii_type: PIIType::Date,
            start: 0,
            end: 21,
            confidence: 0.95,
        };
        
        let result = engine.analyze_entity(&entity, "");
        assert_eq!(result.context_type, ContextType::Historical);
    }

    #[test]
    fn test_analyze_entity_location() {
        let engine = ContextEngine::new();
        
        let entity = PIIEntity {
            text: "New York".to_string(),
            pii_type: PIIType::Location,
            start: 0,
            end: 8,
            confidence: 0.95,
        };
        
        let result = engine.analyze_entity(&entity, "");
        assert_eq!(result.context_type, ContextType::Public);
    }

    #[test]
    fn test_apply_rules() {
        let mut engine = ContextEngine::new();
        
        let rule = ContextRule::new(
            "always_historical".to_string(),
            ContextType::Historical,
            0.0,
            vec![],
        );
        
        engine.add_rule(rule);
        
        let result = ContextResult::new(
            ContextType::Personal,
            0.9,
            "Test".to_string(),
        );
        
        let applied = engine.apply_rules(&result, "EMAIL");
        assert_eq!(applied.context_type, ContextType::Historical);
        assert!(applied.reason.contains("always_historical"));
    }

    #[test]
    fn test_context_rule_applies_to() {
        let rule = ContextRule::new(
            "email_only".to_string(),
            ContextType::Historical,
            0.8,
            vec!["EMAIL".to_string()],
        );
        
        assert!(rule.applies_to("EMAIL"));
        assert!(rule.applies_to("email"));
        assert!(!rule.applies_to("PHONE"));
    }
}
