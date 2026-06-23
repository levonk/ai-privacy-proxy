use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    
    #[error("File error: {0}")]
    FileError(String),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Transformation error: {0}")]
    TransformationError(String),
    
    #[error("Detection error: {0}")]
    DetectionError(String),
    
    #[error("Output format error: {0}")]
    OutputFormatError(String),
    
    #[error("Unknown command: {0}")]
    UnknownCommand(String),
    
    #[error("Missing required argument: {0}")]
    MissingArgument(String),
    
    #[error("Invalid argument value: {0}")]
    InvalidArgument(String),
}

impl From<std::io::Error> for CliError {
    fn from(err: std::io::Error) -> Self {
        CliError::FileError(err.to_string())
    }
}

impl From<serde_json::Error> for CliError {
    fn from(err: serde_json::Error) -> Self {
        CliError::OutputFormatError(err.to_string())
    }
}
