use thiserror::Error;

#[derive(Error, Debug)]
pub enum TuiError {
    #[error("Terminal initialization failed: {0}")]
    TerminalInitFailed(String),

    #[error("Terminal resize failed: {0}")]
    TerminalResizeFailed(String),

    #[error("Event handling failed: {0}")]
    EventHandlingFailed(String),

    #[error("Rendering failed: {0}")]
    RenderingFailed(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Channel error: {0}")]
    ChannelError(String),
}

pub type TuiResult<T> = Result<T, TuiError>;
