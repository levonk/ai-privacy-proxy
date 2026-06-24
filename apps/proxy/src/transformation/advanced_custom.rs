use crate::transformation::config::TransformationParams;
use regex::{Regex, Captures};
use std::collections::HashMap;

/// Advanced custom pattern replacement with capture groups
pub fn advanced_custom_replace(text: &str, params: &TransformationParams) -> Result<String, String> {
    match params {
        TransformationParams::AdvancedCustomPattern {
            pattern,
            replacement,
            capture_groups,
        } => {
            let regex = Regex::new(pattern)
                .map_err(|e| format!("Invalid regex pattern: {}", e))?;
            
            if *capture_groups {
                // Use capture group replacement
                let result = regex.replace_all(text, |caps: &Captures| {
                    apply_replacement_with_groups(replacement, caps)
                });
                Ok(result.to_string())
            } else {
                // Simple replacement
                let result = regex.replace_all(text, replacement);
                Ok(result.to_string())
            }
        }
        _ => Err("Invalid parameters for advanced custom pattern".to_string()),
    }
}

/// Apply replacement string with capture group references
fn apply_replacement_with_groups(replacement: &str, caps: &Captures) -> String {
    let mut result = replacement.to_string();
    
    // Replace $1, $2, etc. with actual capture groups
    for i in 0..caps.len() {
        let group_name = format!("${}", i);
        if let Some(captured) = caps.get(i) {
            result = result.replace(&group_name, captured.as_str());
        }
    }
    
    // Replace named groups like ${name}
    for name in regex::Regex::new(r"\$\{(\w+)\}").unwrap().find_iter(replacement) {
        let group_ref = name.as_str();
        let name_str = &group_ref[2..group_ref.len()-1]; // Extract name between ${}
        if let Some(captured) = caps.name(name_str) {
            result = result.replace(group_ref, captured.as_str());
        }
    }
    
    result
}

/// Pattern template for common advanced patterns
#[derive(Debug, Clone)]
pub struct PatternTemplate {
    /// Template name
    pub name: String,
    /// Regex pattern
    pub pattern: String,
    /// Replacement template
    pub replacement: String,
    /// Whether to use capture groups
    pub use_capture_groups: bool,
    /// Description
    pub description: String,
}

impl PatternTemplate {
    pub fn new(
        name: String,
        pattern: String,
        replacement: String,
        use_capture_groups: bool,
        description: String,
    ) -> Self {
        Self {
            name,
            pattern,
            replacement,
            use_capture_groups,
            description,
        }
    }

    /// Create transformation parameters from this template
    pub fn to_params(&self) -> TransformationParams {
        TransformationParams::AdvancedCustomPattern {
            pattern: self.pattern.clone(),
            replacement: self.replacement.clone(),
            capture_groups: self.use_capture_groups,
        }
    }
}

/// Registry of pattern templates
pub struct PatternTemplateRegistry {
    templates: HashMap<String, PatternTemplate>,
}

impl Default for PatternTemplateRegistry {
    fn default() -> Self {
        let mut registry = Self {
            templates: HashMap::new(),
        };
        
        // Add common templates
        registry.add_template(PatternTemplate::new(
            "email_mask".to_string(),
            r"([a-zA-Z0-9._%+-]+)@([a-zA-Z0-9.-]+\.[a-zA-Z]{2,})".to_string(),
            r"$1@***.$2".to_string(),
            true,
            "Mask email domain while preserving local part and TLD".to_string(),
        ));
        
        registry.add_template(PatternTemplate::new(
            "phone_mask_middle".to_string(),
            r"(\d{3})[-.\s]?(\d{3})[-.\s]?(\d{4})".to_string(),
            r"$1-***-$3".to_string(),
            true,
            "Mask middle 3 digits of phone number".to_string(),
        ));
        
        registry.add_template(PatternTemplate::new(
            "ssn_mask_last4".to_string(),
            r"(\d{3})[-.\s]?(\d{2})[-.\s]?(\d{4})".to_string(),
            r"***-**-$3".to_string(),
            true,
            "Mask first 5 digits of SSN, showing last 4".to_string(),
        ));
        
        registry.add_template(PatternTemplate::new(
            "credit_card_mask_groups".to_string(),
            r"(\d{4})[-\s]?(\d{4})[-\s]?(\d{4})[-\s]?(\d{4})".to_string(),
            r"$1-****-****-$4".to_string(),
            true,
            "Mask middle groups of credit card number".to_string(),
        ));
        
        registry.add_template(PatternTemplate::new(
            "date_mask_year".to_string(),
            r"(\d{1,2})/(\d{1,2})/(\d{2,4})".to_string(),
            r"$1/$2/****".to_string(),
            true,
            "Mask year in date (MM/DD/YYYY format)".to_string(),
        ));
        
        registry.add_template(PatternTemplate::new(
            "ip_mask_last_octet".to_string(),
            r"(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})".to_string(),
            r"$1.$2.$3.***".to_string(),
            true,
            "Mask last octet of IP address".to_string(),
        ));
        
        registry
    }
}

impl PatternTemplateRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a template to the registry
    pub fn add_template(&mut self, template: PatternTemplate) {
        self.templates.insert(template.name.clone(), template);
    }

    /// Get a template by name
    pub fn get_template(&self, name: &str) -> Option<&PatternTemplate> {
        self.templates.get(name)
    }

    /// Get all template names
    pub fn template_names(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }

    /// Apply a template by name
    pub fn apply_template(&self, name: &str, text: &str) -> Result<String, String> {
        let template = self.get_template(name)
            .ok_or_else(|| format!("Template '{}' not found", name))?;
        
        let params = template.to_params();
        advanced_custom_replace(text, &params)
    }

    /// Remove a template
    pub fn remove_template(&mut self, name: &str) -> Option<PatternTemplate> {
        self.templates.remove(name)
    }
}

/// Validate a regex pattern
pub fn validate_pattern(pattern: &str) -> Result<(), String> {
    Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    Ok(())
}

/// Test a pattern against text (dry run)
pub fn test_pattern(pattern: &str, text: &str) -> Result<Vec<String>, String> {
    let regex = Regex::new(pattern)
        .map_err(|e| format!("Invalid regex pattern: {}", e))?;
    
    let matches: Vec<String> = regex
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect();
    
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_advanced_custom_replace_simple() {
        let params = TransformationParams::AdvancedCustomPattern {
            pattern: r"\b\d{3}-\d{2}-\d{4}\b".to_string(),
            replacement: "***-**-****".to_string(),
            capture_groups: false,
        };
        
        let result = advanced_custom_replace("SSN: 123-45-6789", &params).unwrap();
        assert_eq!(result, "SSN: ***-**-****");
    }

    #[test]
    fn test_advanced_custom_replace_with_groups() {
        let params = TransformationParams::AdvancedCustomPattern {
            pattern: r"(\d{3})[-.\s]?(\d{3})[-.\s]?(\d{4})".to_string(),
            replacement: r"$1-***-$3".to_string(),
            capture_groups: true,
        };
        
        let result = advanced_custom_replace("Phone: 555-123-4567", &params).unwrap();
        assert_eq!(result, "Phone: 555-***-4567");
    }

    #[test]
    fn test_advanced_custom_replace_named_groups() {
        let params = TransformationParams::AdvancedCustomPattern {
            pattern: r"(?P<area>\d{3})[-.\s]?(?P<exchange>\d{3})[-.\s]?(?P<number>\d{4})".to_string(),
            replacement: r"${area}-***-${number}".to_string(),
            capture_groups: true,
        };
        
        let result = advanced_custom_replace("Phone: 555-123-4567", &params).unwrap();
        assert_eq!(result, "Phone: 555-***-4567");
    }

    #[test]
    fn test_advanced_custom_replace_invalid_regex() {
        let params = TransformationParams::AdvancedCustomPattern {
            pattern: r"[invalid(".to_string(),
            replacement: "test".to_string(),
            capture_groups: false,
        };
        
        let result = advanced_custom_replace("test", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_pattern_template_registry() {
        let registry = PatternTemplateRegistry::new();
        assert!(registry.get_template("email_mask").is_some());
        assert!(registry.get_template("phone_mask_middle").is_some());
    }

    #[test]
    fn test_pattern_template_apply() {
        let registry = PatternTemplateRegistry::new();
        let result = registry.apply_template("email_mask", "Contact: test@example.com").unwrap();
        assert!(result.contains("***"));
    }

    #[test]
    fn test_pattern_template_add_custom() {
        let mut registry = PatternTemplateRegistry::new();
        let template = PatternTemplate::new(
            "custom".to_string(),
            r"\d+".to_string(),
            "NUM".to_string(),
            false,
            "Custom template".to_string(),
        );
        registry.add_template(template);
        
        assert!(registry.get_template("custom").is_some());
    }

    #[test]
    fn test_pattern_template_remove() {
        let mut registry = PatternTemplateRegistry::new();
        registry.remove_template("email_mask");
        assert!(registry.get_template("email_mask").is_none());
    }

    #[test]
    fn test_validate_pattern() {
        assert!(validate_pattern(r"\d+").is_ok());
        assert!(validate_pattern(r"[invalid").is_err());
    }

    #[test]
    fn test_test_pattern() {
        let matches = test_pattern(r"\d{3}-\d{2}-\d{4}", "SSN: 123-45-6789 and 987-65-4321").unwrap();
        assert_eq!(matches.len(), 2);
        assert!(matches.contains(&"123-45-6789".to_string()));
    }

    #[test]
    fn test_apply_replacement_with_groups() {
        let regex = Regex::new(r"(\d{3})-(\d{3})-(\d{4})").unwrap();
        let caps = regex.captures("555-123-4567").unwrap();
        
        let result = apply_replacement_with_groups("$1-XXX-$3", &caps);
        assert_eq!(result, "555-XXX-4567");
    }

    #[test]
    fn test_advanced_custom_invalid_params() {
        let params = TransformationParams::LeaveAlone;
        
        let result = advanced_custom_replace("test", &params);
        assert!(result.is_err());
    }
}
