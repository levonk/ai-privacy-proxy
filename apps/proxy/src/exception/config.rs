use crate::exception::types::{GlobalException, PIITypeException, PriorityStrategy, RegexPattern};
use serde::{Deserialize, Serialize};

/// Exception configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExceptionConfig {
    /// Regex patterns
    pub regex_patterns: Vec<RegexPatternConfig>,
    /// PII-type exceptions
    pub pii_type_exceptions: Vec<PIITypeExceptionConfig>,
    /// Global exceptions
    pub global_exceptions: Vec<GlobalExceptionConfig>,
    /// Priority strategy
    pub priority_strategy: String,
    /// Validation settings
    pub validation: ValidationConfig,
}

/// Regex pattern configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegexPatternConfig {
    pub id: String,
    pub pattern: String,
    pub description: String,
    pub priority: u32,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default)]
    pub max_matches: Option<usize>,
}

/// PII-type exception configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PIITypeExceptionConfig {
    pub id: String,
    pub pii_type: String,
    pub patterns: Vec<String>,
    pub description: String,
    pub priority: u32,
}

/// Global exception configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GlobalExceptionConfig {
    pub id: String,
    pub patterns: Vec<String>,
    pub description: String,
    pub priority: u32,
    #[serde(default = "default_apply_to_all_contexts")]
    pub apply_to_all_contexts: bool,
}

fn default_apply_to_all_contexts() -> bool {
    true
}

/// Validation configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidationConfig {
    #[serde(default = "default_max_complexity")]
    pub max_complexity: usize,
    #[serde(default = "default_max_pattern_length")]
    pub max_pattern_length: usize,
    #[serde(default)]
    pub strict_mode: bool,
}

fn default_max_complexity() -> usize {
    1000
}

fn default_max_pattern_length() -> usize {
    1000
}

impl Default for ExceptionConfig {
    fn default() -> Self {
        Self {
            regex_patterns: vec![],
            pii_type_exceptions: vec![],
            global_exceptions: vec![],
            priority_strategy: "highest_priority".to_string(),
            validation: ValidationConfig::default(),
        }
    }
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            max_complexity: default_max_complexity(),
            max_pattern_length: default_max_pattern_length(),
            strict_mode: false,
        }
    }
}

impl ExceptionConfig {
    /// Create a new exception configuration
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse priority strategy from string
    pub fn parse_priority_strategy(&self) -> Result<PriorityStrategy, String> {
        match self.priority_strategy.to_lowercase().as_str() {
            "highest_priority" => Ok(PriorityStrategy::HighestPriority),
            "lowest_priority" => Ok(PriorityStrategy::LowestPriority),
            "first_match" => Ok(PriorityStrategy::FirstMatch),
            "last_match" => Ok(PriorityStrategy::LastMatch),
            _ => Err(format!("Unknown priority strategy: {}", self.priority_strategy)),
        }
    }

    /// Convert regex pattern config to regex pattern
    pub fn to_regex_pattern(&self, config: &RegexPatternConfig) -> Result<RegexPattern, String> {
        RegexPattern::new(
            config.id.clone(),
            config.pattern.clone(),
            config.description.clone(),
            config.priority,
        )
        .map_err(|e| format!("Failed to create regex pattern: {}", e))
    }

    /// Convert PII-type exception config to PII-type exception
    pub fn to_pii_type_exception(
        &self,
        config: &PIITypeExceptionConfig,
    ) -> PIITypeException {
        PIITypeException {
            id: config.id.clone(),
            pii_type: config.pii_type.clone(),
            patterns: config.patterns.clone(),
            description: config.description.clone(),
            priority: config.priority,
        }
    }

    /// Convert global exception config to global exception
    pub fn to_global_exception(&self, config: &GlobalExceptionConfig) -> GlobalException {
        GlobalException {
            id: config.id.clone(),
            patterns: config.patterns.clone(),
            description: config.description.clone(),
            priority: config.priority,
            apply_to_all_contexts: config.apply_to_all_contexts,
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Validate priority strategy
        if self.parse_priority_strategy().is_err() {
            errors.push(format!("Invalid priority strategy: {}", self.priority_strategy));
        }

        // Validate regex patterns
        for pattern in &self.regex_patterns {
            if pattern.id.is_empty() {
                errors.push("Regex pattern ID cannot be empty".to_string());
            }
            if pattern.pattern.is_empty() {
                errors.push(format!("Regex pattern {} has empty pattern", pattern.id));
            }
        }

        // Validate PII-type exceptions
        for exception in &self.pii_type_exceptions {
            if exception.id.is_empty() {
                errors.push("PII-type exception ID cannot be empty".to_string());
            }
            if exception.pii_type.is_empty() {
                errors.push(format!("PII-type exception {} has empty PII type", exception.id));
            }
            if exception.patterns.is_empty() {
                errors.push(format!("PII-type exception {} has no patterns", exception.id));
            }
        }

        // Validate global exceptions
        for exception in &self.global_exceptions {
            if exception.id.is_empty() {
                errors.push("Global exception ID cannot be empty".to_string());
            }
            if exception.patterns.is_empty() {
                errors.push(format!("Global exception {} has no patterns", exception.id));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Load configuration from YAML string
    pub fn from_yaml(yaml: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(yaml)
    }

    /// Convert configuration to YAML string
    pub fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    /// Load configuration from file
    pub fn from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_yaml::from_str(&content)?;
        config.validate().map_err(|e: Vec<String>| {
            format!("Configuration validation failed: {:?}", e)
        })?;
        Ok(config)
    }

    /// Save configuration to file
    pub fn to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.validate().map_err(|e: Vec<String>| {
            format!("Configuration validation failed: {:?}", e)
        })?;
        let yaml = self.to_yaml()?;
        std::fs::write(path, yaml)?;
        Ok(())
    }

    /// Get all pattern IDs
    pub fn pattern_ids(&self) -> Vec<String> {
        self.regex_patterns.iter().map(|p| p.id.clone()).collect()
    }

    /// Get all PII-type exception IDs
    pub fn pii_type_exception_ids(&self) -> Vec<String> {
        self.pii_type_exceptions.iter().map(|e| e.id.clone()).collect()
    }

    /// Get all global exception IDs
    pub fn global_exception_ids(&self) -> Vec<String> {
        self.global_exceptions.iter().map(|e| e.id.clone()).collect()
    }

    /// Add a regex pattern
    pub fn add_regex_pattern(&mut self, pattern: RegexPatternConfig) {
        self.regex_patterns.push(pattern);
    }

    /// Add a PII-type exception
    pub fn add_pii_type_exception(&mut self, exception: PIITypeExceptionConfig) {
        self.pii_type_exceptions.push(exception);
    }

    /// Add a global exception
    pub fn add_global_exception(&mut self, exception: GlobalExceptionConfig) {
        self.global_exceptions.push(exception);
    }

    /// Remove a regex pattern by ID
    pub fn remove_regex_pattern(&mut self, id: &str) -> bool {
        self.regex_patterns.retain(|p| &p.id != id);
        !self.regex_patterns.iter().any(|p| &p.id == id)
    }

    /// Remove a PII-type exception by ID
    pub fn remove_pii_type_exception(&mut self, id: &str) -> bool {
        self.pii_type_exceptions.retain(|e| &e.id != id);
        !self.pii_type_exceptions.iter().any(|e| &e.id == id)
    }

    /// Remove a global exception by ID
    pub fn remove_global_exception(&mut self, id: &str) -> bool {
        self.global_exceptions.retain(|e| &e.id != id);
        !self.global_exceptions.iter().any(|e| &e.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ExceptionConfig::default();
        assert!(config.regex_patterns.is_empty());
        assert!(config.pii_type_exceptions.is_empty());
        assert!(config.global_exceptions.is_empty());
    }

    #[test]
    fn test_parse_priority_strategy() {
        let mut config = ExceptionConfig::default();
        config.priority_strategy = "highest_priority".to_string();
        assert_eq!(
            config.parse_priority_strategy().unwrap(),
            PriorityStrategy::HighestPriority
        );

        config.priority_strategy = "invalid".to_string();
        assert!(config.parse_priority_strategy().is_err());
    }

    #[test]
    fn test_validate_valid_config() {
        let mut config = ExceptionConfig::default();
        config.regex_patterns.push(RegexPatternConfig {
            id: "test".to_string(),
            pattern: r"\btest\b".to_string(),
            description: "Test".to_string(),
            priority: 10,
            case_sensitive: false,
            max_matches: None,
        });

        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_invalid_config() {
        let mut config = ExceptionConfig::default();
        config.regex_patterns.push(RegexPatternConfig {
            id: "".to_string(),
            pattern: "".to_string(),
            description: "Test".to_string(),
            priority: 10,
            case_sensitive: false,
            max_matches: None,
        });

        assert!(config.validate().is_err());
    }

    #[test]
    fn test_yaml_serialization() {
        let config = ExceptionConfig::default();
        let yaml = config.to_yaml().unwrap();
        let deserialized: ExceptionConfig = serde_yaml::from_str(&yaml).unwrap();
        
        assert_eq!(config, deserialized);
    }

    #[test]
    fn test_add_remove_patterns() {
        let mut config = ExceptionConfig::default();
        
        config.add_regex_pattern(RegexPatternConfig {
            id: "test".to_string(),
            pattern: r"\btest\b".to_string(),
            description: "Test".to_string(),
            priority: 10,
            case_sensitive: false,
            max_matches: None,
        });
        
        assert_eq!(config.regex_patterns.len(), 1);
        
        config.remove_regex_pattern("test");
        assert_eq!(config.regex_patterns.len(), 0);
    }
}
