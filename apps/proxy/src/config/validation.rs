use crate::config::types::{
    AppConfig, ConfidenceThresholds, ContextRules, HotReloadConfig, LoggingConfig, ServerConfig,
};
use crate::config::{ConfigError, ConfigResult};

/// Configuration validator
pub struct ConfigValidator;

impl ConfigValidator {
    /// Validate the complete application configuration
    pub fn validate(config: &AppConfig) -> ConfigResult<()> {
        Self::validate_server(&config.server)?;
        Self::validate_logging(&config.logging)?;
        Self::validate_confidence(&config.confidence)?;
        Self::validate_context(&config.context)?;
        Self::validate_hot_reload(&config.hot_reload)?;
        Ok(())
    }

    /// Validate server configuration
    pub fn validate_server(config: &ServerConfig) -> ConfigResult<()> {
        if config.host.is_empty() {
            return Err(ConfigError::Validation("Server host cannot be empty".to_string()));
        }

        if config.port == 0 {
            return Err(ConfigError::InvalidValue {
                field: "server.port".to_string(),
                value: config.port.to_string(),
            });
        }

        if config.max_body_size == 0 {
            return Err(ConfigError::Validation(
                "Server max_body_size cannot be zero".to_string(),
            ));
        }

        if config.timeout_secs == 0 {
            return Err(ConfigError::Validation(
                "Server timeout_secs cannot be zero".to_string(),
            ));
        }

        Ok(())
    }

    /// Validate logging configuration
    pub fn validate_logging(config: &LoggingConfig) -> ConfigResult<()> {
        let valid_levels = ["trace", "debug", "info", "warn", "error"];
        if !valid_levels.contains(&config.level.as_str()) {
            return Err(ConfigError::InvalidValue {
                field: "logging.level".to_string(),
                value: config.level.clone(),
            });
        }

        if config.log_pii_content {
            // Log a warning about security implications
            tracing::warn!("Logging PII content is enabled - this may expose sensitive data");
        }

        Ok(())
    }

    /// Validate confidence thresholds
    pub fn validate_confidence(config: &ConfidenceThresholds) -> ConfigResult<()> {
        if config.min_confidence < 0.0 || config.min_confidence > 1.0 {
            return Err(ConfigError::InvalidValue {
                field: "confidence.min_confidence".to_string(),
                value: config.min_confidence.to_string(),
            });
        }

        if config.high_confidence < 0.0 || config.high_confidence > 1.0 {
            return Err(ConfigError::InvalidValue {
                field: "confidence.high_confidence".to_string(),
                value: config.high_confidence.to_string(),
            });
        }

        if config.high_confidence < config.min_confidence {
            return Err(ConfigError::Validation(
                "high_confidence must be >= min_confidence".to_string(),
            ));
        }

        // Validate per-PII-type thresholds
        for (pii_type, threshold) in &config.pii_type_thresholds {
            if *threshold < 0.0 || *threshold > 1.0 {
                return Err(ConfigError::InvalidValue {
                    field: format!("confidence.pii_type_thresholds.{}", pii_type),
                    value: threshold.to_string(),
                });
            }
        }

        Ok(())
    }

    /// Validate context rules
    pub fn validate_context(config: &ContextRules) -> ConfigResult<()> {
        if config.context_window == 0 {
            return Err(ConfigError::Validation(
                "context_window cannot be zero".to_string(),
            ));
        }

        if config.context_window > 10000 {
            return Err(ConfigError::Validation(
                "context_window too large (max 10000)".to_string(),
            ));
        }

        Ok(())
    }

    /// Validate hot-reload configuration
    pub fn validate_hot_reload(config: &HotReloadConfig) -> ConfigResult<()> {
        if config.poll_interval_secs == 0 {
            return Err(ConfigError::Validation(
                "poll_interval_secs cannot be zero".to_string(),
            ));
        }

        if config.poll_interval_secs < 1 {
            return Err(ConfigError::Validation(
                "poll_interval_secs must be at least 1 second".to_string(),
            ));
        }

        if config.debounce_ms == 0 {
            return Err(ConfigError::Validation(
                "debounce_ms cannot be zero".to_string(),
            ));
        }

        if config.enabled && config.watch_paths.is_empty() {
            return Err(ConfigError::Validation(
                "hot_reload enabled but no watch_paths specified".to_string(),
            ));
        }

        Ok(())
    }

    /// Validate a numeric value is within range
    pub fn validate_range(value: f64, min: f64, max: f64, field: &str) -> ConfigResult<()> {
        if value < min || value > max {
            return Err(ConfigError::InvalidValue {
                field: field.to_string(),
                value: value.to_string(),
            });
        }
        Ok(())
    }

    /// Validate a string is not empty
    pub fn validate_non_empty(value: &str, field: &str) -> ConfigResult<()> {
        if value.trim().is_empty() {
            return Err(ConfigError::Validation(format!("{} cannot be empty", field)));
        }
        Ok(())
    }

    /// Validate a port number
    pub fn validate_port(port: u16, field: &str) -> ConfigResult<()> {
        if port == 0 {
            return Err(ConfigError::Validation(format!("{} cannot be zero", field)));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detection::types::PIIType;
    use std::collections::HashMap;

    #[test]
    fn test_validate_valid_config() {
        let config = AppConfig::default();
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_validate_server_invalid_host() {
        let mut config = ServerConfig::default();
        config.host = "".to_string();
        assert!(ConfigValidator::validate_server(&config).is_err());
    }

    #[test]
    fn test_validate_server_invalid_port() {
        let mut config = ServerConfig::default();
        config.port = 0;
        assert!(ConfigValidator::validate_server(&config).is_err());
    }

    #[test]
    fn test_validate_server_valid() {
        let config = ServerConfig::default();
        assert!(ConfigValidator::validate_server(&config).is_ok());
    }

    #[test]
    fn test_validate_logging_invalid_level() {
        let mut config = LoggingConfig::default();
        config.level = "invalid".to_string();
        assert!(ConfigValidator::validate_logging(&config).is_err());
    }

    #[test]
    fn test_validate_confidence_invalid_range() {
        let mut config = ConfidenceThresholds::default();
        config.min_confidence = -0.5;
        assert!(ConfigValidator::validate_confidence(&config).is_err());
        
        config.min_confidence = 1.5;
        assert!(ConfigValidator::validate_confidence(&config).is_err());
    }

    #[test]
    fn test_validate_confidence_high_less_than_min() {
        let mut config = ConfidenceThresholds::default();
        config.min_confidence = 0.8;
        config.high_confidence = 0.5;
        assert!(ConfigValidator::validate_confidence(&config).is_err());
    }

    #[test]
    fn test_validate_confidence_pii_type_threshold() {
        let mut config = ConfidenceThresholds::default();
        let mut pii_type_thresholds = HashMap::new();
        pii_type_thresholds.insert(PIIType::Email, 1.5);
        config.pii_type_thresholds = pii_type_thresholds;
        assert!(ConfigValidator::validate_confidence(&config).is_err());
    }

    #[test]
    fn test_validate_context_invalid_window() {
        let mut config = ContextRules::default();
        config.context_window = 0;
        assert!(ConfigValidator::validate_context(&config).is_err());
        
        config.context_window = 20000;
        assert!(ConfigValidator::validate_context(&config).is_err());
    }

    #[test]
    fn test_validate_hot_reload_no_watch_paths() {
        let mut config = HotReloadConfig::default();
        config.enabled = true;
        assert!(ConfigValidator::validate_hot_reload(&config).is_err());
    }

    #[test]
    fn test_validate_hot_reload_invalid_interval() {
        let mut config = HotReloadConfig::default();
        config.poll_interval_secs = 0;
        assert!(ConfigValidator::validate_hot_reload(&config).is_err());
    }

    #[test]
    fn test_validate_range() {
        assert!(ConfigValidator::validate_range(0.5, 0.0, 1.0, "test").is_ok());
        assert!(ConfigValidator::validate_range(1.5, 0.0, 1.0, "test").is_err());
    }

    #[test]
    fn test_validate_non_empty() {
        assert!(ConfigValidator::validate_non_empty("test", "field").is_ok());
        assert!(ConfigValidator::validate_non_empty("", "field").is_err());
        assert!(ConfigValidator::validate_non_empty("   ", "field").is_err());
    }

    #[test]
    fn test_validate_port() {
        assert!(ConfigValidator::validate_port(8080, "port").is_ok());
        assert!(ConfigValidator::validate_port(0, "port").is_err());
    }
}
