use thiserror::Error;
use std::path::PathBuf;

/// Custom error types for the privacy proxy
#[derive(Error, Debug)]
pub enum PrivacyProxyError {
    #[error("Model error: {0}")]
    Model(#[from] ModelError),

    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Detection error: {0}")]
    Detection(String),

    #[error("Transformation error: {0}")]
    Transformation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("HTTP error: {0}")]
    Http(String),
}

/// Model-specific errors
#[derive(Error, Debug)]
pub enum ModelError {
    #[error("Model not found at path: {0}")]
    ModelNotFound(PathBuf),

    #[error("Model loading failed: {0}")]
    LoadFailed(String),

    #[error("Model inference failed: {0}")]
    InferenceFailed(String),

    #[error("Model configuration error: {0}")]
    ConfigError(String),

    #[error("Model download not implemented")]
    DownloadNotImplemented,

    #[error("Device not available: {0}")]
    DeviceNotAvailable(String),
}

/// Configuration-specific errors
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Configuration file not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Configuration parsing error: {0}")]
    ParseError(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Missing required field: {0}")]
    MissingField(String),
}

pub type Result<T> = std::result::Result<T, PrivacyProxyError>;
