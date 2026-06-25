use crate::multi_tenant::storage::{StorageError, TenantStorage};
use crate::multi_tenant::types::{TenantConfig, TenantId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use thiserror::Error;

/// Errors that can occur during configuration operations
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Configuration not found for tenant: {0}")]
    ConfigNotFound(TenantId),
    
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    
    #[error("Configuration validation failed: {0}")]
    ValidationError(String),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

/// Result type for configuration operations
pub type ConfigResult<T> = Result<T, ConfigError>;

/// Global configuration defaults
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfigDefaults {
    /// Default PII detection enabled
    pub pii_detection_enabled: bool,
    
    /// Default transformation enabled
    pub transformation_enabled: bool,
    
    /// Default log PII content
    pub log_pii_content: bool,
    
    /// Default TOON enabled
    pub toon_enabled: bool,
    
    /// Default retention days
    pub default_retention_days: Option<u32>,
    
    /// Default max users
    pub default_max_users: usize,
    
    /// Default storage quota in bytes
    pub default_storage_quota_bytes: u64,
}

impl Default for GlobalConfigDefaults {
    fn default() -> Self {
        GlobalConfigDefaults {
            pii_detection_enabled: true,
            transformation_enabled: true,
            log_pii_content: false,
            toon_enabled: false,
            default_retention_days: Some(30),
            default_max_users: 100,
            default_storage_quota_bytes: 1_000_000_000, // 1GB
        }
    }
}

/// Tenant configuration manager
#[derive(Clone)]
pub struct TenantConfigManager {
    storage: TenantStorage,
    defaults: GlobalConfigDefaults,
    config_cache: Arc<RwLock<HashMap<TenantId, TenantConfig>>>,
}

impl TenantConfigManager {
    /// Create a new tenant configuration manager
    pub fn new(storage: TenantStorage, defaults: GlobalConfigDefaults) -> Self {
        TenantConfigManager {
            storage,
            defaults,
            config_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create with default configuration
    pub fn with_defaults(storage: TenantStorage) -> Self {
        TenantConfigManager {
            storage,
            defaults: GlobalConfigDefaults::default(),
            config_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get configuration for a tenant
    pub fn get_config(&self, tenant_id: TenantId) -> ConfigResult<TenantConfig> {
        // Try cache first
        {
            let cache = self.config_cache.read()
                .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
            
            if let Some(config) = cache.get(&tenant_id) {
                return Ok(config.clone());
            }
        }

        // Load from storage
        let config = self.storage.get_tenant_config(tenant_id)?;
        
        // Update cache
        {
            let mut cache = self.config_cache.write()
                .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
            cache.insert(tenant_id, config.clone());
        }

        Ok(config)
    }

    /// Update configuration for a tenant
    pub fn update_config(
        &self,
        tenant_id: TenantId,
        config: TenantConfig,
    ) -> ConfigResult<()> {
        // Validate configuration
        self.validate_config(&config)?;

        // Update in storage
        self.storage.update_tenant_config(tenant_id, config.clone())?;

        // Update cache
        {
            let mut cache = self.config_cache.write()
                .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
            cache.insert(tenant_id, config);
        }

        Ok(())
    }

    /// Reset configuration to defaults for a tenant
    pub fn reset_to_defaults(&self, tenant_id: TenantId) -> ConfigResult<()> {
        let default_config = self.create_default_config();
        self.update_config(tenant_id, default_config)
    }

    /// Create a default configuration
    pub fn create_default_config(&self) -> TenantConfig {
        TenantConfig {
            pii_detection_enabled: self.defaults.pii_detection_enabled,
            transformation_enabled: self.defaults.transformation_enabled,
            confidence_thresholds: None,
            transformation_rules: None,
            allowed_pii_types: vec![],
            blocked_pii_types: vec![],
            context_rules: None,
            log_pii_content: self.defaults.log_pii_content,
            retention_days: self.defaults.default_retention_days,
            toon_enabled: self.defaults.toon_enabled,
            settings: HashMap::new(),
        }
    }

    /// Validate a tenant configuration
    pub fn validate_config(&self, config: &TenantConfig) -> ConfigResult<()> {
        // Validate confidence thresholds
        if let Some(thresholds) = &config.confidence_thresholds {
            for (key, value) in thresholds {
                if *value < 0.0 || *value > 1.0 {
                    return Err(ConfigError::ValidationError(
                        format!("Invalid confidence threshold for {}: {}", key, value)
                    ));
                }
            }
        }

        // Validate retention days
        if let Some(days) = config.retention_days {
            if days == 0 {
                return Err(ConfigError::ValidationError(
                    "Retention days cannot be zero".to_string()
                ));
            }
        }

        // Security check: log_pii_content should be false in production
        if config.log_pii_content {
            tracing::warn!("Tenant has log_pii_content enabled - security risk");
        }

        Ok(())
    }

    /// Merge configuration with defaults
    pub fn merge_with_defaults(&self, config: TenantConfig) -> TenantConfig {
        let defaults = self.create_default_config();
        
        TenantConfig {
            pii_detection_enabled: config.pii_detection_enabled,
            transformation_enabled: config.transformation_enabled,
            confidence_thresholds: config.confidence_thresholds.or(defaults.confidence_thresholds),
            transformation_rules: config.transformation_rules.or(defaults.transformation_rules),
            allowed_pii_types: if config.allowed_pii_types.is_empty() {
                defaults.allowed_pii_types
            } else {
                config.allowed_pii_types
            },
            blocked_pii_types: if config.blocked_pii_types.is_empty() {
                defaults.blocked_pii_types
            } else {
                config.blocked_pii_types
            },
            context_rules: config.context_rules.or(defaults.context_rules),
            log_pii_content: config.log_pii_content,
            retention_days: config.retention_days.or(defaults.retention_days),
            toon_enabled: config.toon_enabled,
            settings: {
                let mut merged = defaults.settings;
                for (k, v) in config.settings {
                    merged.insert(k, v);
                }
                merged
            },
        }
    }

    /// Clear configuration cache for a tenant
    pub fn clear_cache(&self, tenant_id: TenantId) -> ConfigResult<()> {
        let mut cache = self.config_cache.write()
            .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
        
        cache.remove(&tenant_id);
        Ok(())
    }

    /// Clear all configuration cache
    pub fn clear_all_cache(&self) -> ConfigResult<()> {
        let mut cache = self.config_cache.write()
            .map_err(|e| ConfigError::SerializationError(e.to_string()))?;
        
        cache.clear();
        Ok(())
    }

    /// Get global defaults
    pub fn get_defaults(&self) -> &GlobalConfigDefaults {
        &self.defaults
    }

    /// Update global defaults
    pub fn update_defaults(&mut self, defaults: GlobalConfigDefaults) {
        self.defaults = defaults;
    }
}

/// Configuration validator
pub struct ConfigValidator;

impl ConfigValidator {
    /// Validate confidence threshold
    pub fn validate_confidence_threshold(value: f64) -> ConfigResult<()> {
        if value < 0.0 || value > 1.0 {
            return Err(ConfigError::ValidationError(
                format!("Confidence threshold must be between 0.0 and 1.0, got {}", value)
            ));
        }
        Ok(())
    }

    /// Validate PII type name
    pub fn validate_pii_type_name(name: &str) -> ConfigResult<()> {
        if name.is_empty() {
            return Err(ConfigError::ValidationError(
                "PII type name cannot be empty".to_string()
            ));
        }
        
        if name.len() > 100 {
            return Err(ConfigError::ValidationError(
                "PII type name too long (max 100 characters)".to_string()
            ));
        }

        Ok(())
    }

    /// Validate retention days
    pub fn validate_retention_days(days: u32) -> ConfigResult<()> {
        if days == 0 {
            return Err(ConfigError::ValidationError(
                "Retention days cannot be zero".to_string()
            ));
        }
        
        if days > 3650 {
            return Err(ConfigError::ValidationError(
                "Retention days too large (max 3650 days = 10 years)".to_string()
            ));
        }

        Ok(())
    }

    /// Validate setting key
    pub fn validate_setting_key(key: &str) -> ConfigResult<()> {
        if key.is_empty() {
            return Err(ConfigError::ValidationError(
                "Setting key cannot be empty".to_string()
            ));
        }
        
        if key.contains(' ') || key.contains('\t') || key.contains('\n') {
            return Err(ConfigError::ValidationError(
                "Setting key cannot contain whitespace".to_string()
            ));
        }

        Ok(())
    }

    /// Validate setting value
    pub fn validate_setting_value(value: &str) -> ConfigResult<()> {
        if value.len() > 10000 {
            return Err(ConfigError::ValidationError(
                "Setting value too long (max 10000 characters)".to_string()
            ));
        }

        Ok(())
    }
}

/// Configuration diff for tracking changes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigDiff {
    /// Changed fields
    pub changed_fields: Vec<String>,
    /// Added fields
    pub added_fields: Vec<String>,
    /// Removed fields
    pub removed_fields: Vec<String>,
}

impl ConfigDiff {
    /// Create a new empty diff
    pub fn new() -> Self {
        ConfigDiff {
            changed_fields: Vec::new(),
            added_fields: Vec::new(),
            removed_fields: Vec::new(),
        }
    }

    /// Compare two configurations
    pub fn compare(old: &TenantConfig, new: &TenantConfig) -> Self {
        let mut diff = ConfigDiff::new();

        // Compare boolean fields
        if old.pii_detection_enabled != new.pii_detection_enabled {
            diff.changed_fields.push("pii_detection_enabled".to_string());
        }
        if old.transformation_enabled != new.transformation_enabled {
            diff.changed_fields.push("transformation_enabled".to_string());
        }
        if old.log_pii_content != new.log_pii_content {
            diff.changed_fields.push("log_pii_content".to_string());
        }
        if old.toon_enabled != new.toon_enabled {
            diff.changed_fields.push("toon_enabled".to_string());
        }

        // Compare optional fields
        if old.confidence_thresholds != new.confidence_thresholds {
            diff.changed_fields.push("confidence_thresholds".to_string());
        }
        if old.transformation_rules != new.transformation_rules {
            diff.changed_fields.push("transformation_rules".to_string());
        }
        if old.context_rules != new.context_rules {
            diff.changed_fields.push("context_rules".to_string());
        }
        if old.retention_days != new.retention_days {
            diff.changed_fields.push("retention_days".to_string());
        }

        // Compare lists
        if old.allowed_pii_types != new.allowed_pii_types {
            diff.changed_fields.push("allowed_pii_types".to_string());
        }
        if old.blocked_pii_types != new.blocked_pii_types {
            diff.changed_fields.push("blocked_pii_types".to_string());
        }

        // Compare settings
        let old_keys: std::collections::HashSet<_> = old.settings.keys().collect();
        let new_keys: std::collections::HashSet<_> = new.settings.keys().collect();

        for key in &old_keys - &new_keys {
            diff.removed_fields.push(key.clone());
        }

        for key in &new_keys - &old_keys {
            diff.added_fields.push(key.clone());
        }

        for key in &old_keys & &new_keys {
            if old.settings.get(key) != new.settings.get(key) {
                diff.changed_fields.push(format!("settings.{}", key));
            }
        }

        diff
    }

    /// Check if there are any changes
    pub fn has_changes(&self) -> bool {
        !self.changed_fields.is_empty() || !self.added_fields.is_empty() || !self.removed_fields.is_empty()
    }
}

impl Default for ConfigDiff {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_default_config() {
        let manager = TenantConfigManager::with_defaults(TenantStorage::new());
        let config = manager.create_default_config();
        
        assert!(config.pii_detection_enabled);
        assert!(config.transformation_enabled);
        assert!(!config.log_pii_content);
    }

    #[test]
    fn test_validate_config_valid() {
        let manager = TenantConfigManager::with_defaults(TenantStorage::new());
        let config = manager.create_default_config();
        
        assert!(manager.validate_config(&config).is_ok());
    }

    #[test]
    fn test_validate_config_invalid_threshold() {
        let manager = TenantConfigManager::with_defaults(TenantStorage::new());
        let mut config = manager.create_default_config();
        
        let mut thresholds = HashMap::new();
        thresholds.insert("test".to_string(), 1.5); // Invalid > 1.0
        config.confidence_thresholds = Some(thresholds);
        
        assert!(manager.validate_config(&config).is_err());
    }

    #[test]
    fn test_validate_config_invalid_retention() {
        let manager = TenantConfigManager::with_defaults(TenantStorage::new());
        let mut config = manager.create_default_config();
        
        config.retention_days = Some(0); // Invalid
        assert!(manager.validate_config(&config).is_err());
    }

    #[test]
    fn test_config_diff() {
        let old = TenantConfig::default();
        let mut new = TenantConfig::default();
        new.pii_detection_enabled = false;
        
        let diff = ConfigDiff::compare(&old, &new);
        assert!(diff.has_changes());
        assert!(diff.changed_fields.contains(&"pii_detection_enabled".to_string()));
    }

    #[test]
    fn test_config_validator_confidence() {
        assert!(ConfigValidator::validate_confidence_threshold(0.5).is_ok());
        assert!(ConfigValidator::validate_confidence_threshold(0.0).is_ok());
        assert!(ConfigValidator::validate_confidence_threshold(1.0).is_ok());
        assert!(ConfigValidator::validate_confidence_threshold(1.5).is_err());
        assert!(ConfigValidator::validate_confidence_threshold(-0.5).is_err());
    }

    #[test]
    fn test_config_validator_retention() {
        assert!(ConfigValidator::validate_retention_days(30).is_ok());
        assert!(ConfigValidator::validate_retention_days(3650).is_ok());
        assert!(ConfigValidator::validate_retention_days(0).is_err());
        assert!(ConfigValidator::validate_retention_days(4000).is_err());
    }

    #[test]
    fn test_config_validator_pii_type() {
        assert!(ConfigValidator::validate_pii_type_name("email").is_ok());
        assert!(ConfigValidator::validate_pii_type_name("").is_err());
        assert!(ConfigValidator::validate_pii_type_name(&"a".repeat(101)).is_err());
    }

    #[test]
    fn test_config_validator_setting_key() {
        assert!(ConfigValidator::validate_setting_key("valid_key").is_ok());
        assert!(ConfigValidator::validate_setting_key("").is_err());
        assert!(ConfigValidator::validate_setting_key("invalid key").is_err());
    }
}
