pub mod bulk;
pub mod error;
pub mod generator;
pub mod style;
pub mod types;

// Re-exports for convenience
pub use bulk::{BulkItem, BulkRequest};
pub use error::QrError;
pub use generator::{GenerateRequest, GenerateResult};
pub use style::QrStyle;
pub use types::{
    EmailData, ErrorCorrectionLevel, OutputFormat, QrContent, VCardData, WiFiData, WiFiEncryption,
};
