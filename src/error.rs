use thiserror::Error;

#[derive(Error, Debug)]
pub enum ShowreelError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Capture error: {0}")]
    Capture(String),

    #[error("Export error: {0}")]
    Export(String),

    #[error("Processing error: {0}")]
    Processing(String),

    #[error("AI service error: {0}")]
    AiService(String),

    #[error("Browser automation error: {0}")]
    Browser(String),

    #[error("Terminal PTY error: {0}")]
    Terminal(String),

    #[error("FFmpeg not found or misconfigured: {0}")]
    FFmpeg(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, ShowreelError>;
