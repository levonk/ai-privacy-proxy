use crate::config::types::AppConfig;
use crate::config::ConfigResult;
use serde_json::Value;

/// Configuration schema generator and validator
pub struct ConfigSchema;

impl ConfigSchema {
    /// Generate a JSON schema for the configuration
    pub fn generate_json_schema() -> Value {
        serde_json::json!({
            "$schema": "http://json-schema.org/draft-07/schema#",
            "title": "AI Privacy Proxy Configuration",
            "description": "Configuration schema for the AI Privacy Proxy service",
            "type": "object",
            "properties": {
                "server": {
                    "type": "object",
                    "description": "HTTP server configuration",
                    "properties": {
                        "host": {
                            "type": "string",
                            "description": "Server host address",
                            "default": "127.0.0.1"
                        },
                        "port": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": 65535,
                            "description": "Server port",
                            "default": 8080
                        },
                        "max_body_size": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "Maximum request body size in bytes",
                            "default": 10485760
                        },
                        "timeout_secs": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "Request timeout in seconds",
                            "default": 30
                        }
                    },
                    "required": ["host", "port", "max_body_size", "timeout_secs"]
                },
                "logging": {
                    "type": "object",
                    "description": "Logging configuration",
                    "properties": {
                        "level": {
                            "type": "string",
                            "enum": ["trace", "debug", "info", "warn", "error"],
                            "description": "Log level",
                            "default": "info"
                        },
                        "console": {
                            "type": "boolean",
                            "description": "Whether to log to stdout",
                            "default": true
                        },
                        "file_path": {
                            "type": ["string", "null"],
                            "description": "Optional log file path"
                        },
                        "log_pii_content": {
                            "type": "boolean",
                            "description": "Whether to include PII content in logs (WARNING: security risk)",
                            "default": false
                        }
                    },
                    "required": ["level", "console", "log_pii_content"]
                },
                "transformation": {
                    "type": "object",
                    "description": "PII transformation configuration",
                    "properties": {
                        "pii_configs": {
                            "type": "object",
                            "description": "Per-PII-type transformation settings"
                        },
                        "default_mode": {
                            "type": "string",
                            "description": "Default transformation mode",
                            "default": "RedactSameLength"
                        }
                    },
                    "required": ["pii_configs", "default_mode"]
                },
                "confidence": {
                    "type": "object",
                    "description": "Confidence threshold configuration",
                    "properties": {
                        "min_confidence": {
                            "type": "number",
                            "minimum": 0.0,
                            "maximum": 1.0,
                            "description": "Minimum confidence score",
                            "default": 0.5
                        },
                        "high_confidence": {
                            "type": "number",
                            "minimum": 0.0,
                            "maximum": 1.0,
                            "description": "High confidence threshold",
                            "default": 0.8
                        },
                        "pii_type_thresholds": {
                            "type": "object",
                            "description": "Per-PII-type confidence thresholds"
                        }
                    },
                    "required": ["min_confidence", "high_confidence"]
                },
                "context": {
                    "type": "object",
                    "description": "Context-aware detection rules",
                    "properties": {
                        "enabled": {
                            "type": "boolean",
                            "description": "Whether context-aware detection is enabled",
                            "default": true
                        },
                        "context_window": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": 10000,
                            "description": "Context window size in characters",
                            "default": 100
                        },
                        "sensitive_keywords": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "Keywords that indicate higher sensitivity"
                        },
                        "safe_keywords": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "Keywords that indicate lower sensitivity"
                        },
                        "pii_context_rules": {
                            "type": "object",
                            "description": "Per-PII-type context rules"
                        }
                    },
                    "required": ["enabled", "context_window"]
                },
                "hot_reload": {
                    "type": "object",
                    "description": "Hot-reload configuration",
                    "properties": {
                        "enabled": {
                            "type": "boolean",
                            "description": "Whether hot-reload is enabled",
                            "default": false
                        },
                        "poll_interval_secs": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "Polling interval in seconds",
                            "default": 5
                        },
                        "debounce_ms": {
                            "type": "integer",
                            "minimum": 1,
                            "description": "Debounce delay in milliseconds",
                            "default": 1000
                        },
                        "watch_paths": {
                            "type": "array",
                            "items": {"type": "string"},
                            "description": "Configuration file paths to watch"
                        }
                    },
                    "required": ["enabled", "poll_interval_secs", "debounce_ms"]
                },
                "model_config_path": {
                    "type": "string",
                    "description": "Path to model configuration file",
                    "default": "config/model.yaml"
                }
            },
            "required": ["server", "logging", "transformation", "confidence", "context", "hot_reload", "model_config_path"]
        })
    }

    /// Validate configuration against the schema
    pub fn validate_against_schema(config: &AppConfig) -> ConfigResult<()> {
        // Since we're using Rust types with serde, the schema validation
        // is essentially done at compile time. This method provides
        // runtime validation for any additional constraints.
        
        crate::config::validation::ConfigValidator::validate(config)
    }

    /// Get schema documentation in markdown format
    pub fn get_documentation() -> String {
        r#"# AI Privacy Proxy Configuration Schema

## Overview

The AI Privacy Proxy uses a YAML or JSON configuration file to control its behavior. This document describes the available configuration options.

## Server Configuration

```yaml
server:
  host: "127.0.0.1"          # Server host address
  port: 8080                 # Server port (1-65535)
  max_body_size: 10485760    # Max request body size in bytes (default: 10MB)
  timeout_secs: 30           # Request timeout in seconds
```

## Logging Configuration

```yaml
logging:
  level: "info"              # Log level: trace, debug, info, warn, error
  console: true             # Log to stdout
  file_path: null           # Optional log file path
  log_pii_content: false    # WARNING: Setting to true may expose sensitive data
```

## Transformation Configuration

```yaml
transformation:
  pii_configs:              # Per-PII-type transformation settings
    Email:
      mode: "RedactSameLength"
      params:
        char: "*"
  default_mode: "RedactSameLength"  # Default transformation mode
```

## Confidence Thresholds

```yaml
confidence:
  min_confidence: 0.5       # Minimum confidence score (0.0-1.0)
  high_confidence: 0.8      # High confidence threshold (0.0-1.0)
  pii_type_thresholds:      # Per-PII-type thresholds
    SSN: 0.9
    CreditCard: 0.85
```

## Context Rules

```yaml
context:
  enabled: true              # Enable context-aware detection
  context_window: 100       # Context window size in characters
  sensitive_keywords:       # Keywords indicating higher sensitivity
    - "password"
    - "secret"
  safe_keywords:            # Keywords indicating false positives
    - "example"
    - "test"
```

## Hot-Reload Configuration

```yaml
hot_reload:
  enabled: false            # Enable hot-reload
  poll_interval_secs: 5     # Polling interval in seconds
  debounce_ms: 1000         # Debounce delay in milliseconds
  watch_paths:              # Files to watch for changes
    - "/path/to/config.yaml"
```

## Model Configuration

```yaml
model_config_path: "config/model.yaml"  # Path to model configuration
```

## Security Notes

- Never set `log_pii_content: true` in production environments
- Use environment-specific configuration files
- Restrict file permissions on configuration files
- Validate configuration values before deployment
"#.to_string()
    }

    /// Export schema to a file
    pub fn export_schema(path: &std::path::Path) -> ConfigResult<()> {
        let schema = Self::generate_json_schema();
        let content = serde_json::to_string_pretty(&schema)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Export documentation to a file
    pub fn export_documentation(path: &std::path::Path) -> ConfigResult<()> {
        let docs = Self::get_documentation();
        std::fs::write(path, docs)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_json_schema() {
        let schema = ConfigSchema::generate_json_schema();
        assert!(schema.is_object());
        assert!(schema.get("$schema").is_some());
        assert!(schema.get("properties").is_some());
    }

    #[test]
    fn test_validate_against_schema() {
        let config = AppConfig::default();
        assert!(ConfigSchema::validate_against_schema(&config).is_ok());
    }

    #[test]
    fn test_get_documentation() {
        let docs = ConfigSchema::get_documentation();
        assert!(docs.contains("Server Configuration"));
        assert!(docs.contains("Logging Configuration"));
        assert!(docs.contains("Security Notes"));
    }

    #[test]
    fn test_export_schema() {
        use tempfile::NamedTempFile;
        let temp_file = NamedTempFile::new().unwrap();
        
        let result = ConfigSchema::export_schema(temp_file.path());
        assert!(result.is_ok());
        
        let content = std::fs::read_to_string(temp_file.path()).unwrap();
        assert!(content.contains("$schema"));
    }

    #[test]
    fn test_export_documentation() {
        use tempfile::NamedTempFile;
        let temp_file = NamedTempFile::new().unwrap();
        
        let result = ConfigSchema::export_documentation(temp_file.path());
        assert!(result.is_ok());
        
        let content = std::fs::read_to_string(temp_file.path()).unwrap();
        assert!(content.contains("AI Privacy Proxy Configuration Schema"));
    }
}
