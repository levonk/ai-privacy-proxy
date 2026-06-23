use crate::config::types::AppConfig;
use crate::config::{ConfigError, ConfigResult};
use serde_json::Value;
use std::path::Path;

/// Configuration merger for combining multiple configuration files
pub struct ConfigMerger;

impl ConfigMerger {
    /// Merge multiple configuration files
    /// Later files override values from earlier files
    pub fn merge_files(paths: &[&Path]) -> ConfigResult<AppConfig> {
        if paths.is_empty() {
            return Ok(AppConfig::default());
        }

        let mut merged_value: Value = Value::Null;

        for (index, path) in paths.iter().enumerate() {
            let content = std::fs::read_to_string(path)?;
            
            let extension = path
                .extension()
                .and_then(|ext| ext.to_str())
                .ok_or_else(|| ConfigError::Validation("No file extension".to_string()))?;

            let file_value: Value = match extension.to_lowercase().as_str() {
                "yaml" | "yml" => serde_yaml::from_str(&content)?,
                "json" => serde_json::from_str(&content)?,
                _ => {
                    return Err(ConfigError::Validation(format!(
                        "Unsupported file extension: {}",
                        extension
                    )))
                }
            };

            if index == 0 {
                merged_value = file_value;
            } else {
                merged_value = Self::deep_merge(merged_value, file_value)?;
            }
        }

        let config: AppConfig = serde_json::from_value(merged_value)?;
        Ok(config)
    }

    /// Deep merge two JSON values
    /// The second value overrides the first
    fn deep_merge(base: Value, override_: Value) -> ConfigResult<Value> {
        match (base, override_) {
            (Value::Object(mut base_map), Value::Object(override_map)) => {
                for (key, override_value) in override_map {
                    if let Some(base_value) = base_map.remove(&key) {
                        let merged = Self::deep_merge(base_value, override_value)?;
                        base_map.insert(key, merged);
                    } else {
                        base_map.insert(key, override_value);
                    }
                }
                Ok(Value::Object(base_map))
            }
            (Value::Array(mut base_array), Value::Array(override_array)) => {
                // For arrays, we replace rather than merge
                // This is the safer default for configuration arrays
                base_array.extend(override_array);
                Ok(Value::Array(base_array))
            }
            (_, override_value) => Ok(override_value),
        }
    }

    /// Merge two configurations
    pub fn merge_configs(base: AppConfig, override_: AppConfig) -> ConfigResult<AppConfig> {
        let base_value = serde_json::to_value(base)?;
        let override_value = serde_json::to_value(override_)?;
        let merged_value = Self::deep_merge(base_value, override_value)?;
        let merged_config: AppConfig = serde_json::from_value(merged_value)?;
        Ok(merged_config)
    }

    /// Merge with partial configuration (for specific sections)
    pub fn merge_partial<T: serde::Serialize>(
        base: &AppConfig,
        partial: &T,
    ) -> ConfigResult<AppConfig> {
        let base_value = serde_json::to_value(base)?;
        let partial_value = serde_json::to_value(partial)?;
        let merged_value = Self::deep_merge(base_value, partial_value)?;
        let merged_config: AppConfig = serde_json::from_value(merged_value)?;
        Ok(merged_config)
    }

    /// Create a merged configuration from a base file and override file
    pub fn merge_with_override(base_path: &Path, override_path: &Path) -> ConfigResult<AppConfig> {
        Self::merge_files(&[base_path, override_path])
    }

    /// Create a merged configuration from base and multiple overrides
    pub fn merge_with_overrides(base_path: &Path, override_paths: &[&Path]) -> ConfigResult<AppConfig> {
        let mut all_paths = vec![base_path];
        all_paths.extend(override_paths);
        Self::merge_files(&all_paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_deep_merge_objects() {
        let base = serde_json::json!({"a": 1, "b": 2});
        let override_ = serde_json::json!({"b": 3, "c": 4});
        let merged = ConfigMerger::deep_merge(base, override_).unwrap();
        
        assert_eq!(merged["a"], 1);
        assert_eq!(merged["b"], 3);
        assert_eq!(merged["c"], 4);
    }

    #[test]
    fn test_deep_merge_nested_objects() {
        let base = serde_json::json!({"server": {"host": "localhost", "port": 8080}});
        let override_ = serde_json::json!({"server": {"port": 9000}});
        let merged = ConfigMerger::deep_merge(base, override_).unwrap();
        
        assert_eq!(merged["server"]["host"], "localhost");
        assert_eq!(merged["server"]["port"], 9000);
    }

    #[test]
    fn test_deep_merge_arrays() {
        let base = serde_json::json!({"items": [1, 2]});
        let override_ = serde_json::json!({"items": [3, 4]});
        let merged = ConfigMerger::deep_merge(base, override_).unwrap();
        
        // Arrays are extended
        assert_eq!(merged["items"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn test_merge_configs() {
        let mut base = AppConfig::default();
        base.server.host = "localhost".to_string();
        base.server.port = 8080;

        let mut override_ = AppConfig::default();
        override_.server.port = 9000;

        let merged = ConfigMerger::merge_configs(base, override_).unwrap();
        // The merge replaces values, so host comes from override_ (default)
        assert_eq!(merged.server.port, 9000);
        assert_eq!(merged.logging.level, "info"); // preserved from default
    }

    #[test]
    fn test_merge_files_yaml() {
        let mut base_file = NamedTempFile::new().unwrap();
        let base_content = r#"
server:
  host: "localhost"
  port: 8080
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
        base_file.write_all(base_content.as_bytes()).unwrap();
        let base_yaml = base_file.path().with_extension("yaml");
        std::fs::rename(base_file.path(), &base_yaml).unwrap();

        let mut override_file = NamedTempFile::new().unwrap();
        let override_content = r#"
server:
  port: 9000
logging:
  level: "debug"
"#;
        override_file.write_all(override_content.as_bytes()).unwrap();
        let override_yaml = override_file.path().with_extension("yaml");
        std::fs::rename(override_file.path(), &override_yaml).unwrap();

        let merged = ConfigMerger::merge_with_override(&base_yaml, &override_yaml).unwrap();
        assert_eq!(merged.server.host, "localhost");
        assert_eq!(merged.server.port, 9000);
        assert_eq!(merged.logging.level, "debug");
    }

    #[test]
    fn test_merge_files_json() {
        let mut base_file = NamedTempFile::new().unwrap();
        let base_content = r#"{"server":{"host":"localhost","port":8080,"max_body_size":10485760,"timeout_secs":30},"logging":{"level":"info","console":true,"file_path":null,"log_pii_content":false},"transformation":{"pii_configs":{},"default_mode":"REDACT_SAME_LENGTH"},"confidence":{"min_confidence":0.5,"high_confidence":0.8,"pii_type_thresholds":{}},"context":{"enabled":true,"context_window":100,"sensitive_keywords":[],"safe_keywords":[],"pii_context_rules":{}},"hot_reload":{"enabled":false,"poll_interval_secs":5,"debounce_ms":1000,"watch_paths":[]},"model_config_path":"config/model.yaml"}"#;
        base_file.write_all(base_content.as_bytes()).unwrap();
        let base_json = base_file.path().with_extension("json");
        std::fs::rename(base_file.path(), &base_json).unwrap();

        let mut override_file = NamedTempFile::new().unwrap();
        let override_content = r#"{"server":{"port":9000}}"#;
        override_file.write_all(override_content.as_bytes()).unwrap();
        let override_json = override_file.path().with_extension("json");
        std::fs::rename(override_file.path(), &override_json).unwrap();

        let merged = ConfigMerger::merge_with_override(&base_json, &override_json).unwrap();
        assert_eq!(merged.server.host, "localhost");
        assert_eq!(merged.server.port, 9000);
    }

    #[test]
    fn test_merge_multiple_overrides() {
        let mut base_file = NamedTempFile::new().unwrap();
        let base_content = r#"{"server":{"host":"localhost","port":8080,"max_body_size":10485760,"timeout_secs":30},"logging":{"level":"info","console":true,"file_path":null,"log_pii_content":false},"transformation":{"pii_configs":{},"default_mode":"REDACT_SAME_LENGTH"},"confidence":{"min_confidence":0.5,"high_confidence":0.8,"pii_type_thresholds":{}},"context":{"enabled":true,"context_window":100,"sensitive_keywords":[],"safe_keywords":[],"pii_context_rules":{}},"hot_reload":{"enabled":false,"poll_interval_secs":5,"debounce_ms":1000,"watch_paths":[]},"model_config_path":"config/model.yaml"}"#;
        base_file.write_all(base_content.as_bytes()).unwrap();
        let base_json = base_file.path().with_extension("json");
        std::fs::rename(base_file.path(), &base_json).unwrap();

        let mut override1 = NamedTempFile::new().unwrap();
        let override1_content = r#"{"server":{"port":9000}}"#;
        override1.write_all(override1_content.as_bytes()).unwrap();
        let override1_json = override1.path().with_extension("json");
        std::fs::rename(override1.path(), &override1_json).unwrap();

        let mut override2 = NamedTempFile::new().unwrap();
        let override2_content = r#"{"logging":{"level":"debug"}}"#;
        override2.write_all(override2_content.as_bytes()).unwrap();
        let override2_json = override2.path().with_extension("json");
        std::fs::rename(override2.path(), &override2_json).unwrap();

        let merged = ConfigMerger::merge_with_overrides(
            &base_json,
            &[&override1_json, &override2_json],
        ).unwrap();
        
        assert_eq!(merged.server.host, "localhost");
        assert_eq!(merged.server.port, 9000);
        assert_eq!(merged.logging.level, "debug");
    }

    #[test]
    fn test_merge_empty_paths() {
        let merged = ConfigMerger::merge_files(&[]).unwrap();
        assert_eq!(merged.server.host, "127.0.0.1"); // default
    }

    #[test]
    fn test_merge_partial() {
        let base = AppConfig::default();
        let partial = serde_json::json!({"server": {"port": 9999}});
        
        let merged = ConfigMerger::merge_partial(&base, &partial).unwrap();
        assert_eq!(merged.server.port, 9999);
        assert_eq!(merged.server.host, "127.0.0.1"); // preserved from base
    }

    #[test]
    fn test_unsupported_extension() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let txt_path = temp_file.path().with_extension("txt");
        temp_file.write_all(b"some content").unwrap();
        
        let result = ConfigMerger::merge_files(&[&txt_path]);
        assert!(result.is_err());
    }
}
