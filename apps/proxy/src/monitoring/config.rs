use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    /// Logging configuration
    pub logging: LoggingConfig,
    
    /// Metrics configuration
    pub metrics: MetricsConfig,
    
    /// Tracing configuration
    pub tracing: TracingConfig,
    
    /// Health check configuration
    pub health: HealthConfig,
    
    /// Alert configuration
    pub alerts: AlertConfig,
    
    /// Resource monitoring configuration
    pub resources: ResourceConfig,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            logging: LoggingConfig::default(),
            metrics: MetricsConfig::default(),
            tracing: TracingConfig::default(),
            health: HealthConfig::default(),
            alerts: AlertConfig::default(),
            resources: ResourceConfig::default(),
        }
    }
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,
    
    /// Whether to use JSON format
    pub json_format: bool,
    
    /// Whether to include timestamps
    pub include_timestamps: bool,
    
    /// Whether to include target/module
    pub include_target: bool,
    
    /// Whether to include thread IDs
    pub include_thread_ids: bool,
    
    /// Log file path (optional)
    pub log_file: Option<String>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            json_format: false,
            include_timestamps: true,
            include_target: true,
            include_thread_ids: false,
            log_file: None,
        }
    }
}

/// Metrics configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    /// Whether metrics are enabled
    pub enabled: bool,
    
    /// Metrics endpoint path
    pub endpoint: String,
    
    /// Metrics port
    pub port: u16,
    
    /// Whether to include detailed metrics
    pub detailed: bool,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: "/metrics".to_string(),
            port: 9090,
            detailed: true,
        }
    }
}

/// Tracing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingConfig {
    /// Whether tracing is enabled
    pub enabled: bool,
    
    /// Sample rate (0.0 to 1.0)
    pub sample_rate: f64,
    
    /// Maximum span age in seconds
    pub max_span_age_seconds: u64,
    
    /// Whether to export traces
    pub export_traces: bool,
    
    /// Export endpoint (optional)
    pub export_endpoint: Option<String>,
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            sample_rate: 1.0,
            max_span_age_seconds: 3600,
            export_traces: false,
            export_endpoint: None,
        }
    }
}

/// Health check configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthConfig {
    /// Health check endpoint path
    pub endpoint: String,
    
    /// Health check interval in seconds
    pub check_interval_seconds: u64,
    
    /// Components to check
    pub components: Vec<String>,
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            endpoint: "/health".to_string(),
            check_interval_seconds: 30,
            components: vec![
                "model".to_string(),
                "proxy".to_string(),
                "detection".to_string(),
                "transformation".to_string(),
            ],
        }
    }
}

/// Alert configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertConfig {
    /// Whether alerts are enabled
    pub enabled: bool,
    
    /// Alert definitions
    pub alerts: HashMap<String, AlertDefinitionConfig>,
    
    /// Alert cooldown in seconds
    pub default_cooldown_seconds: u64,
}

impl Default for AlertConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            alerts: HashMap::new(),
            default_cooldown_seconds: 300,
        }
    }
}

/// Alert definition configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertDefinitionConfig {
    /// Metric to monitor
    pub metric: String,
    
    /// Condition type (greater_than, less_than, equal_to)
    pub condition_type: String,
    
    /// Threshold value
    pub threshold: f64,
    
    /// Severity (info, warning, error, critical)
    pub severity: String,
    
    /// Cooldown in seconds
    pub cooldown_seconds: u64,
    
    /// Whether the alert is enabled
    pub enabled: bool,
}

/// Resource monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceConfig {
    /// Whether resource monitoring is enabled
    pub enabled: bool,
    
    /// Collection interval in seconds
    pub collection_interval_seconds: u64,
    
    /// Maximum samples to keep
    pub max_samples: usize,
}

impl Default for ResourceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            collection_interval_seconds: 10,
            max_samples: 1000,
        }
    }
}

impl MonitoringConfig {
    /// Load configuration from environment variables
    pub fn from_env() -> Self {
        let mut config = Self::default();
        
        // Logging
        if let Ok(level) = std::env::var("LOG_LEVEL") {
            config.logging.level = level;
        }
        if let Ok(json_format) = std::env::var("LOG_JSON_FORMAT") {
            config.logging.json_format = json_format.parse().unwrap_or(false);
        }
        
        // Metrics
        if let Ok(enabled) = std::env::var("METRICS_ENABLED") {
            config.metrics.enabled = enabled.parse().unwrap_or(true);
        }
        if let Ok(port) = std::env::var("METRICS_PORT") {
            config.metrics.port = port.parse().unwrap_or(9090);
        }
        
        // Tracing
        if let Ok(enabled) = std::env::var("TRACING_ENABLED") {
            config.tracing.enabled = enabled.parse().unwrap_or(true);
        }
        if let Ok(sample_rate) = std::env::var("TRACING_SAMPLE_RATE") {
            config.tracing.sample_rate = sample_rate.parse().unwrap_or(1.0);
        }
        
        // Health
        if let Ok(endpoint) = std::env::var("HEALTH_ENDPOINT") {
            config.health.endpoint = endpoint;
        }
        
        // Alerts
        if let Ok(enabled) = std::env::var("ALERTS_ENABLED") {
            config.alerts.enabled = enabled.parse().unwrap_or(true);
        }
        
        // Resources
        if let Ok(enabled) = std::env::var("RESOURCE_MONITORING_ENABLED") {
            config.resources.enabled = enabled.parse().unwrap_or(true);
        }
        
        config
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<(), String> {
        // Validate log level
        match self.logging.level.to_lowercase().as_str() {
            "trace" | "debug" | "info" | "warn" | "error" => {},
            _ => return Err(format!("Invalid log level: {}", self.logging.level)),
        }
        
        // Validate sample rate
        if self.tracing.sample_rate < 0.0 || self.tracing.sample_rate > 1.0 {
            return Err(format!("Invalid sample rate: {}", self.tracing.sample_rate));
        }
        
        // Validate ports
        if self.metrics.port == 0 {
            return Err("Metrics port cannot be 0".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = MonitoringConfig::default();
        
        assert_eq!(config.logging.level, "info");
        assert!(config.metrics.enabled);
        assert!(config.tracing.enabled);
    }

    #[test]
    fn test_config_from_env() {
        std::env::set_var("LOG_LEVEL", "debug");
        std::env::set_var("METRICS_PORT", "8080");
        
        let config = MonitoringConfig::from_env();
        
        assert_eq!(config.logging.level, "debug");
        assert_eq!(config.metrics.port, 8080);
        
        std::env::remove_var("LOG_LEVEL");
        std::env::remove_var("METRICS_PORT");
    }

    #[test]
    fn test_validate_config() {
        let config = MonitoringConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_invalid_log_level() {
        let mut config = MonitoringConfig::default();
        config.logging.level = "invalid".to_string();
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_sample_rate() {
        let mut config = MonitoringConfig::default();
        config.tracing.sample_rate = 1.5;
        
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_validate_invalid_port() {
        let mut config = MonitoringConfig::default();
        config.metrics.port = 0;
        
        assert!(config.validate().is_err());
    }
}
