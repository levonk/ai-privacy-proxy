use thiserror::Error;

/// Configuration error types
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("YAML parsing error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    
    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Configuration file not found: {0}")]
    NotFound(String),
    
    #[error("Invalid configuration value: {field} = {value}")]
    InvalidValue { field: String, value: String },
    
    #[error("Merge conflict: {0}")]
    MergeConflict(String),
    
    #[error("Hot-reload error: {0}")]
    HotReload(String),
    
    #[error("Environment variable error: {0}")]
    EnvVar(#[from] std::env::VarError),
}

/// Configuration result type
pub type ConfigResult<T> = Result<T, ConfigError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_error_display() {
        let err = ConfigError::Validation("Invalid threshold".to_string());
        assert_eq!(err.to_string(), "Validation error: Invalid threshold");
    }

    #[test]
    fn test_invalid_value_error() {
        let err = ConfigError::InvalidValue {
            field: "port".to_string(),
            value: "abc".to_string(),
        };
        assert!(err.to_string().contains("port"));
        assert!(err.to_string().contains("abc"));
    }
}
