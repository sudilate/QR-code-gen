use thiserror::Error;

/// Errors that can occur during QR code generation
#[derive(Debug, Error)]
pub enum QrError {
    /// Input validation failed
    #[error("Validation error: {0}")]
    Validation(String),

    /// QR code generation failed
    #[error("Generation error: {0}")]
    Generation(String),
}
