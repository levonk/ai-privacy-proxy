use crate::context::engine::ContextRule;
use crate::context::types::ContextType;
use serde::{Deserialize, Serialize};

/// Context configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextConfig {
    /// Historical date threshold in years
    pub historical_threshold_years: Option<i64>,
    /// Public locations list
    pub public_locations: Option<Vec<String>>,
    /// User identifiers for user reference detection
    pub user_identifiers: Option<Vec<String>>,
    /// Business keywords
    pub business_keywords: Option<Vec<String>>,
    /// Personal keywords
    pub personal_keywords: Option<Vec<String>>,
    /// High confidence threshold
    pub high_confidence_threshold: Option<f64>,
    /// Medium confidence threshold
    pub medium_confidence_threshold: Option<f64>,
    /// Context rules
    pub rules: Option<Vec<ContextRuleConfig>>,
}

/// Context rule configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextRuleConfig {
    /// Rule name
    pub name: String,
    /// Context type
    pub context_type: String,
    /// Minimum confidence threshold
    pub min_confidence: f64,
    /// PII types this rule applies to
    pub pii_types: Vec<String>,
    /// Whether this rule is enabled
    pub enabled: bool,
}

impl ContextConfig {
    /// Create a new context config with defaults
    pub fn new() -> Self {
        Self {
            historical_threshold_years: Some(100),
            public_locations: Some(Vec::new()),
            user_identifiers: Some(Vec::new()),
            business_keywords: Some(Vec::new()),
            personal_keywords: Some(Vec::new()),
            high_confidence_threshold: Some(0.8),
            medium_confidence_threshold: Some(0.5),
            rules: Some(Vec::new()),
        }
    }

    /// Create a new context config with minimal defaults
    pub fn minimal() -> Self {
        Self {
            historical_threshold_years: None,
            public_locations: None,
            user_identifiers: None,
            business_keywords: None,
            personal_keywords: None,
            high_confidence_threshold: None,
            medium_confidence_threshold: None,
            rules: None,
        }
    }

    /// Convert to ContextRule
    pub fn to_context_rules(&self) -> Vec<ContextRule> {
        match &self.rules {
            Some(rules) => rules
                .iter()
                .filter_map(|rule_config| {
                    let context_type = ContextType::from_str(&rule_config.context_type)?;
                    Some(ContextRule::new(
                        rule_config.name.clone(),
                        context_type,
                        rule_config.min_confidence,
                        rule_config.pii_types.clone(),
                    ))
                })
                .collect(),
            None => Vec::new(),
        }
    }

    /// Add a public location
    pub fn add_public_location(&mut self, location: String) {
        if let Some(ref mut locations) = self.public_locations {
            locations.push(location);
        } else {
            self.public_locations = Some(vec![location]);
        }
    }

    /// Add a user identifier
    pub fn add_user_identifier(&mut self, identifier: String) {
        if let Some(ref mut identifiers) = self.user_identifiers {
            identifiers.push(identifier);
        } else {
            self.user_identifiers = Some(vec![identifier]);
        }
    }

    /// Add a business keyword
    pub fn add_business_keyword(&mut self, keyword: String) {
        if let Some(ref mut keywords) = self.business_keywords {
            keywords.push(keyword);
        } else {
            self.business_keywords = Some(vec![keyword]);
        }
    }

    /// Add a personal keyword
    pub fn add_personal_keyword(&mut self, keyword: String) {
        if let Some(ref mut keywords) = self.personal_keywords {
            keywords.push(keyword);
        } else {
            self.personal_keywords = Some(vec![keyword]);
        }
    }

    /// Add a context rule
    pub fn add_rule(&mut self, rule: ContextRuleConfig) {
        if let Some(ref mut rules) = self.rules {
            rules.push(rule);
        } else {
            self.rules = Some(vec![rule]);
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), String> {
        // Validate confidence thresholds
        if let Some(high) = self.high_confidence_threshold {
            if high < 0.0 || high > 1.0 {
                return Err("High confidence threshold must be between 0.0 and 1.0".to_string());
            }
        }

        if let Some(medium) = self.medium_confidence_threshold {
            if medium < 0.0 || medium > 1.0 {
                return Err("Medium confidence threshold must be between 0.0 and 1.0".to_string());
            }
        }

        if let (Some(high), Some(medium)) = (self.high_confidence_threshold, self.medium_confidence_threshold) {
            if high <= medium {
                return Err("High confidence threshold must be greater than medium threshold".to_string());
            }
        }

        // Validate historical threshold
        if let Some(threshold) = self.historical_threshold_years {
            if threshold <= 0 {
                return Err("Historical threshold must be positive".to_string());
            }
        }

        // Validate rules
        if let Some(rules) = &self.rules {
            for rule in rules {
                if rule.min_confidence < 0.0 || rule.min_confidence > 1.0 {
                    return Err(format!(
                        "Rule '{}' has invalid confidence threshold: {}",
                        rule.name, rule.min_confidence
                    ));
                }

                if ContextType::from_str(&rule.context_type).is_none() {
                    return Err(format!(
                        "Rule '{}' has invalid context type: {}",
                        rule.name, rule.context_type
                    ));
                }
            }
        }

        Ok(())
    }

    /// Merge with another config (other takes precedence)
    pub fn merge(&mut self, other: ContextConfig) {
        if other.historical_threshold_years.is_some() {
            self.historical_threshold_years = other.historical_threshold_years;
        }
        if other.public_locations.is_some() {
            self.public_locations = other.public_locations;
        }
        if other.user_identifiers.is_some() {
            self.user_identifiers = other.user_identifiers;
        }
        if other.business_keywords.is_some() {
            self.business_keywords = other.business_keywords;
        }
        if other.personal_keywords.is_some() {
            self.personal_keywords = other.personal_keywords;
        }
        if other.high_confidence_threshold.is_some() {
            self.high_confidence_threshold = other.high_confidence_threshold;
        }
        if other.medium_confidence_threshold.is_some() {
            self.medium_confidence_threshold = other.medium_confidence_threshold;
        }
        if other.rules.is_some() {
            self.rules = other.rules;
        }
    }
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextRuleConfig {
    /// Create a new context rule config
    pub fn new(
        name: String,
        context_type: String,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_config_new() {
        let config = ContextConfig::new();
        assert!(config.historical_threshold_years.is_some());
        assert!(config.public_locations.is_some());
        assert!(config.high_confidence_threshold.is_some());
    }

    #[test]
    fn test_context_config_minimal() {
        let config = ContextConfig::minimal();
        assert!(config.historical_threshold_years.is_none());
        assert!(config.public_locations.is_none());
    }

    #[test]
    fn test_add_public_location() {
        let mut config = ContextConfig::new();
        config.add_public_location("New York".to_string());
        
        assert_eq!(config.public_locations.unwrap().len(), 1);
    }

    #[test]
    fn test_add_user_identifier() {
        let mut config = ContextConfig::new();
        config.add_user_identifier("john@example.com".to_string());
        
        assert_eq!(config.user_identifiers.unwrap().len(), 1);
    }

    #[test]
    fn test_validate_valid() {
        let config = ContextConfig::new();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_invalid_high_threshold() {
        let mut config = ContextConfig::new();
        config.high_confidence_threshold = Some(1.5);
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_threshold_order() {
        let mut config = ContextConfig::new();
        config.high_confidence_threshold = Some(0.5);
        config.medium_confidence_threshold = Some(0.8);
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_historical_threshold() {
        let mut config = ContextConfig::new();
        config.historical_threshold_years = Some(-10);
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_rule_confidence() {
        let mut config = ContextConfig::new();
        let rule = ContextRuleConfig::new(
            "test".to_string(),
            "HISTORICAL".to_string(),
            1.5,
            vec![],
        );
        config.add_rule(rule);
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_rule_context_type() {
        let mut config = ContextConfig::new();
        let rule = ContextRuleConfig::new(
            "test".to_string(),
            "INVALID_TYPE".to_string(),
            0.8,
            vec![],
        );
        config.add_rule(rule);
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_merge() {
        let mut config = ContextConfig::minimal();
        let other = ContextConfig {
            historical_threshold_years: Some(50),
            public_locations: Some(vec!["New York".to_string()]),
            user_identifiers: None,
            business_keywords: None,
            personal_keywords: None,
            high_confidence_threshold: None,
            medium_confidence_threshold: None,
            rules: None,
        };
        
        config.merge(other);
        
        assert_eq!(config.historical_threshold_years, Some(50));
        assert_eq!(config.public_locations.unwrap().len(), 1);
    }

    #[test]
    fn test_to_context_rules() {
        let mut config = ContextConfig::new();
        let rule_config = ContextRuleConfig::new(
            "test_rule".to_string(),
            "HISTORICAL".to_string(),
            0.8,
            vec![],
        );
        config.add_rule(rule_config);
        
        let rules = config.to_context_rules();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].name, "test_rule");
    }
}
