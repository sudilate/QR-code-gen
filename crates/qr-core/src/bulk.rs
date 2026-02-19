use std::io::Write;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::error::QrError;
use crate::generator::{self, GenerateRequest, GenerateResult};

/// A single item in a bulk generation request
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BulkItem {
    /// Unique identifier/filename for this QR code (without extension)
    pub name: String,

    /// The generation request for this item
    #[serde(flatten)]
    pub request: GenerateRequest,
}

/// Request to generate multiple QR codes
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BulkRequest {
    pub items: Vec<BulkItem>,
}

/// Generate multiple QR codes and return them as a ZIP archive
pub fn generate_bulk(request: &BulkRequest) -> Result<Vec<u8>, QrError> {
    if request.items.is_empty() {
        return Err(QrError::Validation(
            "Bulk request must contain at least one item".to_string(),
        ));
    }

    if request.items.len() > 500 {
        return Err(QrError::Validation(
            "Bulk request cannot exceed 500 items".to_string(),
        ));
    }

    let mut zip_buffer = Vec::new();
    {
        let mut zip = ZipWriter::new(std::io::Cursor::new(&mut zip_buffer));

        for (i, item) in request.items.iter().enumerate() {
            let result: GenerateResult = generator::generate(&item.request).map_err(|e| {
                QrError::Generation(format!("Failed to generate QR code #{}: {}", i + 1, e))
            })?;

            let filename = format!("{}.{}", item.name, result.extension);
            let options =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

            zip.start_file(filename, options)
                .map_err(|e| QrError::Generation(format!("Failed to create ZIP entry: {}", e)))?;

            zip.write_all(&result.data)
                .map_err(|e| QrError::Generation(format!("Failed to write ZIP data: {}", e)))?;
        }

        zip.finish()
            .map_err(|e| QrError::Generation(format!("Failed to finalize ZIP: {}", e)))?;
    }

    Ok(zip_buffer)
}
