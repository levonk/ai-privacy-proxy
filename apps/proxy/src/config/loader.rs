use crate::config::types::AppConfig;
use crate::config::{ConfigError, ConfigResult};
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// Configuration loader supporting YAML and JSON formats
pub struct ConfigLoader;

impl ConfigLoader {
    /// Load configuration from a file (YAML or JSON)
    pub fn load_from_file(path: &Path) -> ConfigResult<AppConfig> {
        if !path.exists() {
            return Err(ConfigError::NotFound(path.to_string_lossy().to_string()));
        }

        let content = fs::read_to_string(path)?;
        
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| ConfigError::Validation("No file extension".to_string()))?;

        match extension.to_lowercase().as_str() {
            "yaml" | "yml" => Self::load_from_yaml(&content),
            "json" => Self::load_from_json(&content),
            _ => Err(ConfigError::Validation(format!(
                "Unsupported file extension: {}",
                extension
            ))),
        }
    }

    /// Load configuration from YAML string
    pub fn load_from_yaml(content: &str) -> ConfigResult<AppConfig> {
        let config: AppConfig = serde_yaml::from_str(content)?;
        Ok(config)
    }

    /// Load configuration from JSON string
    pub fn load_from_json(content: &str) -> ConfigResult<AppConfig> {
        let config: AppConfig = serde_json::from_str(content)?;
        Ok(config)
    }

    /// Load configuration from a directory (looks for config.yaml, config.yml, or config.json)
    pub fn load_from_directory(dir: &Path) -> ConfigResult<AppConfig> {
        let yaml_path = dir.join("config.yaml");
        let yml_path = dir.join("config.yml");
        let json_path = dir.join("config.json");

        if yaml_path.exists() {
            Self::load_from_file(&yaml_path)
        } else if yml_path.exists() {
            Self::load_from_file(&yml_path)
        } else if json_path.exists() {
            Self::load_from_file(&json_path)
        } else {
            Err(ConfigError::NotFound(format!(
                "No configuration file found in directory: {}",
                dir.display()
            )))
        }
    }

    /// Load configuration with fallback to default if file not found
    pub fn load_or_default(path: &Path) -> AppConfig {
        Self::load_from_file(path).unwrap_or_else(|_| AppConfig::default())
    }

    /// Save configuration to a file (format determined by extension)
    pub fn save_to_file(config: &AppConfig, path: &Path) -> ConfigResult<()> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| ConfigError::Validation("No file extension".to_string()))?;

        let content = match extension.to_lowercase().as_str() {
            "yaml" | "yml" => serde_yaml::to_string(config)?,
            "json" => serde_json::to_string_pretty(config)?,
            _ => {
                return Err(ConfigError::Validation(format!(
                    "Unsupported file extension: {}",
                    extension
                )))
            }
        };

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(path, content)?;
        Ok(())
    }

    /// Load a partial configuration (for merging)
    pub fn load_partial<T: for<'de> Deserialize<'de>>(path: &Path) -> ConfigResult<T> {
        let content = fs::read_to_string(path)?;
        
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| ConfigError::Validation("No file extension".to_string()))?;

        match extension.to_lowercase().as_str() {
            "yaml" | "yml" => Ok(serde_yaml::from_str(&content)?),
            "json" => Ok(serde_json::from_str(&content)?),
            _ => Err(ConfigError::Validation(format!(
                "Unsupported file extension: {}",
                extension
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_load_from_yaml() {
        let yaml_content = r#"
server:
  host: "127.0.0.1"
  port: 8080
  max_body_size: 10485760
  timeout_secs: 30
logging:
  level: "debug"
  console: true
  file_path: null
  log_pii_content: false
transformation:
  pii_configs: {}
  default_mode: "REDACT_SAME_LENGTH"
confidence:
  min_confidence: 0.5
  high_confidence: 0.8
  pii_type_thresholds: {}
context:
  enabled: true
  context_window: 100
  sensitive_keywords: []
  safe_keywords: []
  pii_context_rules: {}
hot_reload:
  enabled: false
  poll_interval_secs: 5
  debounce_ms: 1000
  watch_paths: []
model_config_path: "config/model.yaml"
"#;
        let config = ConfigLoader::load_from_yaml(yaml_content).unwrap();
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.logging.level, "debug");
    }

    #[test]
    fn test_load_from_json() {
        let json_content = r#"
{
  "server": {
    "host": "0.0.0.0",
    "port": 9000,
    "max_body_size": 10485760,
    "timeout_secs": 30
  },
  "logging": {
    "level": "warn",
    "console": true,
    "file_path": null,
    "log_pii_content": false
  },
  "transformation": {
    "pii_configs": {},
    "default_mode": "REDACT_SAME_LENGTH"
  },
  "confidence": {
    "min_confidence": 0.5,
    "high_confidence": 0.8,
    "pii_type_thresholds": {}
  },
  "context": {
    "enabled": true,
    "context_window": 100,
    "sensitive_keywords": [],
    "safe_keywords": [],
    "pii_context_rules": {}
  },
  "hot_reload": {
    "enabled": false,
    "poll_interval_secs": 5,
    "debounce_ms": 1000,
    "watch_paths": []
  },
  "model_config_path": "config/model.yaml"
}
"#;
        let config = ConfigLoader::load_from_json(json_content).unwrap();
        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.server.port, 9000);
        assert_eq!(config.logging.level, "warn");
    }

    #[test]
    fn test_load_from_file_yaml() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let yaml_content = r#"
server:
  host: "localhost"
  port: 3000
  max_body_size: 10485760
  timeout_secs: 30
logging:
  level: "info"
  console: true
  file_path: null
  log_pii_content: false
transformation:
  pii_configs: {}
  default_mode: "REDACT_SAME_LENGTH"
confidence:
  min_confidence: 0.5
  high_confidence: 0.8
  pii_type_thresholds: {}
context:
  enabled: true
  context_window: 100
  sensitive_keywords: []
  safe_keywords: []
  pii_context_rules: {}
hot_reload:
  enabled: false
  poll_interval_secs: 5
  debounce_ms: 1000
  watch_paths: []
model_config_path: "config/model.yaml"
"#;
        temp_file.write_all(yaml_content.as_bytes()).unwrap();
        
        // Rename to have .yaml extension
        let yaml_path = temp_file.path().with_extension("yaml");
        std::fs::rename(temp_file.path(), &yaml_path).unwrap();
        
        let config = ConfigLoader::load_from_file(&yaml_path).unwrap();
        assert_eq!(config.server.host, "localhost");
        assert_eq!(config.server.port, 3000);
    }

    #[test]
    fn test_load_from_file_json() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let json_content = r#"{"server":{"host":"test.local","port":5000,"max_body_size":10485760,"timeout_secs":30},"logging":{"level":"info","console":true,"file_path":null,"log_pii_content":false},"transformation":{"pii_configs":{},"default_mode":"REDACT_SAME_LENGTH"},"confidence":{"min_confidence":0.5,"high_confidence":0.8,"pii_type_thresholds":{}},"context":{"enabled":true,"context_window":100,"sensitive_keywords":[],"safe_keywords":[],"pii_context_rules":{}},"hot_reload":{"enabled":false,"poll_interval_secs":5,"debounce_ms":1000,"watch_paths":[]},"model_config_path":"config/model.yaml"}"#;
        temp_file.write_all(json_content.as_bytes()).unwrap();
        
        // Rename to have .json extension
        let json_path = temp_file.path().with_extension("json");
        std::fs::rename(temp_file.path(), &json_path).unwrap();
        
        let config = ConfigLoader::load_from_file(&json_path).unwrap();
        assert_eq!(config.server.host, "test.local");
        assert_eq!(config.server.port, 5000);
    }

    #[test]
    fn test_load_or_default() {
        let non_existent = Path::new("/non/existent/path.yaml");
        let config = ConfigLoader::load_or_default(&non_existent);
        assert_eq!(config.server.host, "127.0.0.1"); // default value
    }

    #[test]
    fn test_save_to_file_yaml() {
        let config = AppConfig::default();
        let temp_file = NamedTempFile::new().unwrap();
        let yaml_path = temp_file.path().with_extension("yaml");
        
        ConfigLoader::save_to_file(&config, &yaml_path).unwrap();
        
        let loaded = ConfigLoader::load_from_file(&yaml_path).unwrap();
        assert_eq!(loaded.server.host, config.server.host);
        assert_eq!(loaded.server.port, config.server.port);
        assert_eq!(loaded.logging.level, config.logging.level);
    }

    #[test]
    fn test_save_to_file_json() {
        let config = AppConfig::default();
        let temp_file = NamedTempFile::new().unwrap();
        let json_path = temp_file.path().with_extension("json");
        
        ConfigLoader::save_to_file(&config, &json_path).unwrap();
        
        let loaded = ConfigLoader::load_from_file(&json_path).unwrap();
        assert_eq!(loaded.server.host, config.server.host);
    }

    #[test]
    fn test_file_not_found() {
        let result = ConfigLoader::load_from_file(Path::new("/non/existent.yaml"));
        assert!(result.is_err());
    }

    #[test]
    fn test_unsupported_extension() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let txt_path = temp_file.path().with_extension("txt");
        temp_file.write_all(b"some content").unwrap();
        
        let result = ConfigLoader::load_from_file(&txt_path);
        assert!(result.is_err());
    }
}
