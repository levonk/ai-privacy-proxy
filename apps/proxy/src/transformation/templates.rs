use crate::detection::types::PIIType;
use crate::transformation::config::{PIITransformationConfig, TransformationConfig, TransformationParams};
use crate::transformation::modes::TransformationMode;
use std::collections::HashMap;

/// Transformation template for common PII types
#[derive(Debug, Clone)]
pub struct TransformationTemplate {
    /// Template name
    pub name: String,
    /// Description
    pub description: String,
    /// PII type this template applies to
    pub pii_type: PIIType,
    /// Transformation configuration
    pub config: PIITransformationConfig,
}

impl TransformationTemplate {
    pub fn new(
        name: String,
        description: String,
        pii_type: PIIType,
        config: PIITransformationConfig,
    ) -> Self {
        Self {
            name,
            description,
            pii_type,
            config,
        }
    }

    /// Convert to a full TransformationConfig
    pub fn to_full_config(&self) -> TransformationConfig {
        let mut pii_configs = HashMap::new();
        pii_configs.insert(self.pii_type.clone(), self.config.clone());
        
        TransformationConfig {
            pii_configs,
            default_mode: TransformationMode::RedactSameLength,
        }
    }
}

/// Template registry for managing transformation templates
pub struct TemplateRegistry {
    templates: HashMap<String, TransformationTemplate>,
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        let mut registry = Self {
            templates: HashMap::new(),
        };
        
        // Add default templates
        registry.add_default_templates();
        registry
    }
}

impl TemplateRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add default templates
    fn add_default_templates(&mut self) {
        // Email templates
        self.add_template(TransformationTemplate::new(
            "email_mask_domain".to_string(),
            "Mask email domain while preserving local part".to_string(),
            PIIType::Email,
            PIITransformationConfig {
                mode: TransformationMode::AdvancedCustomPattern,
                params: TransformationParams::AdvancedCustomPattern {
                    pattern: r"([a-zA-Z0-9._%+-]+)@([a-zA-Z0-9.-]+\.[a-zA-Z]{2,})".to_string(),
                    replacement: r"$1@***.$2".to_string(),
                    capture_groups: true,
                },
            },
        ));

        self.add_template(TransformationTemplate::new(
            "email_redact_full".to_string(),
            "Fully redact email addresses".to_string(),
            PIIType::Email,
            PIITransformationConfig {
                mode: TransformationMode::RedactSameLength,
                params: TransformationParams::RedactSameLength {
                    char: "*".to_string(),
                },
            },
        ));

        // Phone templates
        self.add_template(TransformationTemplate::new(
            "phone_mask_middle".to_string(),
            "Mask middle digits of phone number".to_string(),
            PIIType::Phone,
            PIITransformationConfig {
                mode: TransformationMode::AdvancedCustomPattern,
                params: TransformationParams::AdvancedCustomPattern {
                    pattern: r"(\d{3})[-.\s]?(\d{3})[-.\s]?(\d{4})".to_string(),
                    replacement: r"$1-***-$3".to_string(),
                    capture_groups: true,
                },
            },
        ));

        self.add_template(TransformationTemplate::new(
            "phone_mask_last4".to_string(),
            "Show only last 4 digits of phone number".to_string(),
            PIIType::Phone,
            PIITransformationConfig {
                mode: TransformationMode::MaskFirstLast,
                params: TransformationParams::MaskFirstLast {
                    first: 0,
                    last: 4,
                    mask_char: "*".to_string(),
                },
            },
        ));

        // SSN templates
        self.add_template(TransformationTemplate::new(
            "ssn_mask_last4".to_string(),
            "Show only last 4 digits of SSN".to_string(),
            PIIType::SSN,
            PIITransformationConfig {
                mode: TransformationMode::MaskFirstLast,
                params: TransformationParams::MaskFirstLast {
                    first: 0,
                    last: 4,
                    mask_char: "*".to_string(),
                },
            },
        ));

        self.add_template(TransformationTemplate::new(
            "ssn_redact_full".to_string(),
            "Fully redact SSN".to_string(),
            PIIType::SSN,
            PIITransformationConfig {
                mode: TransformationMode::RedactFixedLength,
                params: TransformationParams::RedactFixedLength {
                    char: "*".to_string(),
                    length: 11,
                },
            },
        ));

        // Credit card templates
        self.add_template(TransformationTemplate::new(
            "credit_card_mask_groups".to_string(),
            "Mask middle groups of credit card number".to_string(),
            PIIType::CreditCard,
            PIITransformationConfig {
                mode: TransformationMode::AdvancedCustomPattern,
                params: TransformationParams::AdvancedCustomPattern {
                    pattern: r"(\d{4})[-\s]?(\d{4})[-\s]?(\d{4})[-\s]?(\d{4})".to_string(),
                    replacement: r"$1-****-****-$4".to_string(),
                    capture_groups: true,
                },
            },
        ));

        self.add_template(TransformationTemplate::new(
            "credit_card_mask_last4".to_string(),
            "Show only last 4 digits of credit card".to_string(),
            PIIType::CreditCard,
            PIITransformationConfig {
                mode: TransformationMode::MaskFirstLast,
                params: TransformationParams::MaskFirstLast {
                    first: 0,
                    last: 4,
                    mask_char: "*".to_string(),
                },
            },
        ));

        // Date templates
        self.add_template(TransformationTemplate::new(
            "date_perturb_preserve_year".to_string(),
            "Perturb date while preserving year".to_string(),
            PIIType::Date,
            PIITransformationConfig {
                mode: TransformationMode::DatePerturbation,
                params: TransformationParams::DatePerturbation {
                    preserve_year: true,
                    max_days: 30,
                },
            },
        ));

        self.add_template(TransformationTemplate::new(
            "date_perturb_full".to_string(),
            "Fully perturb date including year".to_string(),
            PIIType::Date,
            PIITransformationConfig {
                mode: TransformationMode::DatePerturbation,
                params: TransformationParams::DatePerturbation {
                    preserve_year: false,
                    max_days: 365,
                },
            },
        ));

        // Analytics templates (reversible)
        self.add_template(TransformationTemplate::new(
            "analytics_reversible_hash".to_string(),
            "Reversible hash for analytics purposes".to_string(),
            PIIType::Other,
            PIITransformationConfig {
                mode: TransformationMode::ReversibleHash,
                params: TransformationParams::ReversibleHash {
                    encryption_key: "default_analytics_key".to_string(),
                    prefix: "ANALYTICS_".to_string(),
                },
            },
        ));
    }

    /// Add a custom template
    pub fn add_template(&mut self, template: TransformationTemplate) {
        self.templates.insert(template.name.clone(), template);
    }

    /// Get a template by name
    pub fn get_template(&self, name: &str) -> Option<&TransformationTemplate> {
        self.templates.get(name)
    }

    /// Get all template names
    pub fn template_names(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }

    /// Get templates for a specific PII type
    pub fn get_templates_for_type(&self, pii_type: &PIIType) -> Vec<&TransformationTemplate> {
        self.templates
            .values()
            .filter(|t| &t.pii_type == pii_type)
            .collect()
    }

    /// Remove a template
    pub fn remove_template(&mut self, name: &str) -> Option<TransformationTemplate> {
        self.templates.remove(name)
    }

    /// Build a TransformationConfig from multiple templates
    pub fn build_config_from_templates(&self, template_names: &[String]) -> Result<TransformationConfig, String> {
        let mut pii_configs = HashMap::new();
        
        for name in template_names {
            let template = self.get_template(name)
                .ok_or_else(|| format!("Template '{}' not found", name))?;
            
            pii_configs.insert(template.pii_type.clone(), template.config.clone());
        }
        
        Ok(TransformationConfig {
            pii_configs,
            default_mode: TransformationMode::RedactSameLength,
        })
    }

    /// Get recommended template for a PII type
    pub fn get_recommended_template(&self, pii_type: &PIIType) -> Option<&TransformationTemplate> {
        match pii_type {
            PIIType::Email => self.get_template("email_mask_domain"),
            PIIType::Phone => self.get_template("phone_mask_middle"),
            PIIType::SSN => self.get_template("ssn_mask_last4"),
            PIIType::CreditCard => self.get_template("credit_card_mask_last4"),
            PIIType::Date => self.get_template("date_perturb_preserve_year"),
            _ => None,
        }
    }
}

/// Template builder for creating custom templates
pub struct TemplateBuilder {
    name: String,
    description: String,
    pii_type: PIIType,
    mode: TransformationMode,
    params: Option<TransformationParams>,
}

impl TemplateBuilder {
    pub fn new(name: String, pii_type: PIIType) -> Self {
        Self {
            name,
            description: String::new(),
            pii_type,
            mode: TransformationMode::RedactSameLength,
            params: None,
        }
    }

    pub fn description(mut self, description: String) -> Self {
        self.description = description;
        self
    }

    pub fn mode(mut self, mode: TransformationMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn params(mut self, params: TransformationParams) -> Self {
        self.params = Some(params);
        self
    }

    pub fn build(self) -> Result<TransformationTemplate, String> {
        let params = self.params.unwrap_or_else(|| {
            match self.mode {
                TransformationMode::RedactSameLength => {
                    TransformationParams::RedactSameLength {
                        char: "*".to_string(),
                    }
                }
                TransformationMode::RedactFixedLength => {
                    TransformationParams::RedactFixedLength {
                        char: "*".to_string(),
                        length: 8,
                    }
                }
                TransformationMode::MaskFirstLast => {
                    TransformationParams::MaskFirstLast {
                        first: 2,
                        last: 2,
                        mask_char: "*".to_string(),
                    }
                }
                _ => TransformationParams::LeaveAlone,
            }
        });

        Ok(TransformationTemplate::new(
            self.name,
            self.description,
            self.pii_type,
            PIITransformationConfig {
                mode: self.mode,
                params,
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_registry_default() {
        let registry = TemplateRegistry::new();
        assert!(registry.get_template("email_mask_domain").is_some());
        assert!(registry.get_template("phone_mask_middle").is_some());
    }

    #[test]
    fn test_template_registry_add_custom() {
        let mut registry = TemplateRegistry::new();
        let template = TransformationTemplate::new(
            "custom".to_string(),
            "Custom template".to_string(),
            PIIType::Other,
            PIITransformationConfig {
                mode: TransformationMode::LeaveAlone,
                params: TransformationParams::LeaveAlone,
            },
        );
        
        registry.add_template(template);
        assert!(registry.get_template("custom").is_some());
    }

    #[test]
    fn test_template_registry_get_templates_for_type() {
        let registry = TemplateRegistry::new();
        let email_templates = registry.get_templates_for_type(&PIIType::Email);
        assert!(!email_templates.is_empty());
    }

    #[test]
    fn test_template_registry_build_config() {
        let registry = TemplateRegistry::new();
        let config = registry
            .build_config_from_templates(&["email_mask_domain".to_string()])
            .unwrap();
        
        assert!(config.pii_configs.contains_key(&PIIType::Email));
    }

    #[test]
    fn test_template_registry_recommended() {
        let registry = TemplateRegistry::new();
        let email_template = registry.get_recommended_template(&PIIType::Email);
        assert!(email_template.is_some());
        assert_eq!(email_template.unwrap().name, "email_mask_domain");
    }

    #[test]
    fn test_template_builder() {
        let builder = TemplateBuilder::new("test".to_string(), PIIType::Email)
            .description("Test template".to_string())
            .mode(TransformationMode::RedactSameLength);
        
        let template = builder.build().unwrap();
        assert_eq!(template.name, "test");
        assert_eq!(template.pii_type, PIIType::Email);
    }

    #[test]
    fn test_template_to_full_config() {
        let template = TransformationTemplate::new(
            "test".to_string(),
            "Test".to_string(),
            PIIType::Email,
            PIITransformationConfig {
                mode: TransformationMode::RedactSameLength,
                params: TransformationParams::RedactSameLength {
                    char: "*".to_string(),
                },
            },
        );
        
        let config = template.to_full_config();
        assert!(config.pii_configs.contains_key(&PIIType::Email));
    }

    #[test]
    fn test_template_registry_remove() {
        let mut registry = TemplateRegistry::new();
        registry.remove_template("email_mask_domain");
        assert!(registry.get_template("email_mask_domain").is_none());
    }
}
