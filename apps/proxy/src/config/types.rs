use crate::detection::types::PIIType;
use crate::transformation::config::TransformationConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Confidence threshold configuration for PII detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceThresholds {
    /// Minimum confidence score to consider a detection valid (0.0 to 1.0)
    pub min_confidence: f64,
    /// High confidence threshold for special handling (0.0 to 1.0)
    pub high_confidence: f64,
    /// Per-PII-type confidence overrides
    pub pii_type_thresholds: HashMap<PIIType, f64>,
}

impl Default for ConfidenceThresholds {
    fn default() -> Self {
        let mut pii_type_thresholds = HashMap::new();
        
        // Set stricter thresholds for sensitive PII types
        pii_type_thresholds.insert(PIIType::SSN, 0.9);
        pii_type_thresholds.insert(PIIType::CreditCard, 0.85);
        pii_type_thresholds.insert(PIIType::BankAccount, 0.85);
        pii_type_thresholds.insert(PIIType::Email, 0.7);
        pii_type_thresholds.insert(PIIType::Phone, 0.7);
        
        ConfidenceThresholds {
            min_confidence: 0.5,
            high_confidence: 0.8,
            pii_type_thresholds,
        }
    }
}

/// Context-aware detection rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextRules {
    /// Whether to enable context-aware detection
    pub enabled: bool,
    /// Context window size in characters
    pub context_window: usize,
    /// Keywords that indicate higher sensitivity
    pub sensitive_keywords: Vec<String>,
    /// Keywords that indicate lower sensitivity (false positives)
    pub safe_keywords: Vec<String>,
    /// Per-PII-type context rules
    pub pii_context_rules: HashMap<PIIType, PIIContextRule>,
}

impl Default for ContextRules {
    fn default() -> Self {
        let sensitive_keywords = vec![
            "password".to_string(),
            "secret".to_string(),
            "confidential".to_string(),
            "private".to_string(),
            "sensitive".to_string(),
        ];
        
        let safe_keywords = vec![
            "example".to_string(),
            "test".to_string(),
            "demo".to_string(),
            "sample".to_string(),
            "placeholder".to_string(),
        ];
        
        let mut pii_context_rules = HashMap::new();
        
        // Email context rules
        pii_context_rules.insert(
            PIIType::Email,
            PIIContextRule {
                required_context: vec!["@".to_string()],
                forbidden_context: vec!["example.com".to_string(), "test.com".to_string()],
                boost_keywords: vec!["email".to_string(), "contact".to_string()],
            },
        );
        
        ContextRules {
            enabled: true,
            context_window: 100,
            sensitive_keywords,
            safe_keywords,
            pii_context_rules,
        }
    }
}

/// Context rules for a specific PII type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PIIContextRule {
    /// Required context patterns
    pub required_context: Vec<String>,
    /// Forbidden context patterns (indicates false positive)
    pub forbidden_context: Vec<String>,
    /// Keywords that boost confidence
    pub boost_keywords: Vec<String>,
}

/// Hot-reload configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotReloadConfig {
    /// Whether hot-reload is enabled
    pub enabled: bool,
    /// Polling interval in seconds
    pub poll_interval_secs: u64,
    /// Debounce delay in milliseconds to avoid rapid reloads
    pub debounce_ms: u64,
    /// Configuration file paths to watch
    pub watch_paths: Vec<PathBuf>,
}

impl Default for HotReloadConfig {
    fn default() -> Self {
        HotReloadConfig {
            enabled: false,
            poll_interval_secs: 5,
            debounce_ms: 1000,
            watch_paths: vec![],
        }
    }
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,
    /// Whether to log to stdout
    pub console: bool,
    /// Log file path (optional)
    pub file_path: Option<PathBuf>,
    /// Whether to include PII content in logs (WARNING: security risk)
    pub log_pii_content: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        LoggingConfig {
            level: "info".to_string(),
            console: true,
            file_path: None,
            log_pii_content: false,
        }
    }
}

/// HTTP server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server host
    pub host: String,
    /// Server port
    pub port: u16,
    /// Maximum request body size in bytes
    pub max_body_size: usize,
    /// Request timeout in seconds
    pub timeout_secs: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            host: "127.0.0.1".to_string(),
            port: 8080,
            max_body_size: 10 * 1024 * 1024, // 10MB
            timeout_secs: 30,
        }
    }
}

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Server configuration
    pub server: ServerConfig,
    /// Logging configuration
    pub logging: LoggingConfig,
    /// Transformation configuration
    pub transformation: TransformationConfig,
    /// Confidence thresholds
    pub confidence: ConfidenceThresholds,
    /// Context rules
    pub context: ContextRules,
    /// Hot-reload configuration
    pub hot_reload: HotReloadConfig,
    /// Model configuration path
    pub model_config_path: PathBuf,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            server: ServerConfig::default(),
            logging: LoggingConfig::default(),
            transformation: TransformationConfig::default(),
            confidence: ConfidenceThresholds::default(),
            context: ContextRules::default(),
            hot_reload: HotReloadConfig::default(),
            model_config_path: PathBuf::from("config/model.yaml"),
        }
    }
}

impl AppConfig {
    /// Get confidence threshold for a specific PII type
    pub fn get_confidence_threshold(&self, pii_type: &PIIType) -> f64 {
        self.confidence
            .pii_type_thresholds
            .get(pii_type)
            .copied()
            .unwrap_or(self.confidence.min_confidence)
    }
    
    /// Check if a confidence score meets the minimum threshold
    pub fn is_valid_confidence(&self, pii_type: &PIIType, score: f64) -> bool {
        score >= self.get_confidence_threshold(pii_type)
    }
    
    /// Check if a confidence score is considered high confidence
    pub fn is_high_confidence(&self, score: f64) -> bool {
        score >= self.confidence.high_confidence
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_confidence_thresholds() {
        let thresholds = ConfidenceThresholds::default();
        assert_eq!(thresholds.min_confidence, 0.5);
        assert_eq!(thresholds.high_confidence, 0.8);
        assert!(thresholds.pii_type_thresholds.contains_key(&PIIType::SSN));
    }

    #[test]
    fn test_get_confidence_threshold() {
        let config = AppConfig::default();
        let ssn_threshold = config.get_confidence_threshold(&PIIType::SSN);
        assert_eq!(ssn_threshold, 0.9);
        
        let other_threshold = config.get_confidence_threshold(&PIIType::Other);
        assert_eq!(other_threshold, 0.5);
    }

    #[test]
    fn test_is_valid_confidence() {
        let config = AppConfig::default();
        assert!(config.is_valid_confidence(&PIIType::SSN, 0.95));
        assert!(!config.is_valid_confidence(&PIIType::SSN, 0.85));
    }

    #[test]
    fn test_is_high_confidence() {
        let config = AppConfig::default();
        assert!(config.is_high_confidence(0.9));
        assert!(!config.is_high_confidence(0.7));
    }

    #[test]
    fn test_default_context_rules() {
        let rules = ContextRules::default();
        assert!(rules.enabled);
        assert_eq!(rules.context_window, 100);
        assert!(!rules.sensitive_keywords.is_empty());
    }

    #[test]
    fn test_default_hot_reload_config() {
        let config = HotReloadConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.poll_interval_secs, 5);
    }

    #[test]
    fn test_default_server_config() {
        let config = ServerConfig::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 8080);
    }

    #[test]
    fn test_default_logging_config() {
        let config = LoggingConfig::default();
        assert_eq!(config.level, "info");
        assert!(config.console);
        assert!(!config.log_pii_content);
    }
}
