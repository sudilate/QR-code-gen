use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use qrcode::QrCode;
use std::io::Cursor;

use crate::error::QrError;
use crate::style::QrStyle;
use crate::types::{ErrorCorrectionLevel, OutputFormat, QrContent};

/// Request to generate a single QR code
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GenerateRequest {
    /// Content to encode in the QR code
    pub content: QrContent,

    /// Output image format
    #[serde(default)]
    pub format: OutputFormat,

    /// Error correction level
    #[serde(default)]
    pub error_correction: ErrorCorrectionLevel,

    /// Styling options
    #[serde(default)]
    pub style: QrStyle,
}

/// Result of QR code generation
pub struct GenerateResult {
    /// Raw image data
    pub data: Vec<u8>,

    /// MIME content type
    pub content_type: String,

    /// File extension
    pub extension: String,
}

/// Generate a QR code from the given request
pub fn generate(request: &GenerateRequest) -> Result<GenerateResult, QrError> {
    // Validate inputs
    request
        .content
        .validate()
        .map_err(|e| QrError::Validation(e))?;
    request
        .style
        .validate()
        .map_err(|e| QrError::Validation(e))?;

    // Encode content
    let encoded = request.content.encode();

    // Generate QR code matrix
    let qr = QrCode::with_error_correction_level(
        encoded.as_bytes(),
        request.error_correction.to_qrcode_ec(),
    )
    .map_err(|e| QrError::Generation(format!("Failed to generate QR code: {}", e)))?;

    // Render based on output format
    match request.format {
        OutputFormat::Svg => render_svg(&qr, &request.style),
        OutputFormat::Png => render_raster(&qr, &request.style, ImageFormat::Png),
        OutputFormat::Jpeg => render_raster(&qr, &request.style, ImageFormat::Jpeg),
    }
}

/// Render QR code as SVG
fn render_svg(qr: &QrCode, style: &QrStyle) -> Result<GenerateResult, QrError> {
    let fg = &style.foreground_color;
    let bg = &style.background_color;
    let quiet_zone = style.quiet_zone as i32;

    let modules = qr.to_colors();
    let width = qr.width() as i32;
    let total_size = width + 2 * quiet_zone;

    let mut svg = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total_size} {total_size}" width="{size}" height="{size}">
<rect width="{total_size}" height="{total_size}" fill="{bg}"/>
"#,
        total_size = total_size,
        size = style.size,
        bg = bg
    );

    // Draw each dark module
    for y in 0..width {
        for x in 0..width {
            let idx = (y * width + x) as usize;
            if modules[idx] == qrcode::Color::Dark {
                svg.push_str(&format!(
                    r#"<rect x="{}" y="{}" width="1" height="1" fill="{}"/>"#,
                    x + quiet_zone,
                    y + quiet_zone,
                    fg
                ));
                svg.push('\n');
            }
        }
    }

    svg.push_str("</svg>");

    Ok(GenerateResult {
        data: svg.into_bytes(),
        content_type: OutputFormat::Svg.content_type().to_string(),
        extension: OutputFormat::Svg.extension().to_string(),
    })
}

/// Render QR code as a raster image (PNG or JPEG)
fn render_raster(
    qr: &QrCode,
    style: &QrStyle,
    format: ImageFormat,
) -> Result<GenerateResult, QrError> {
    let fg_color = QrStyle::parse_color(&style.foreground_color)
        .map_err(|e| QrError::Validation(e.to_string()))?;
    let bg_color = QrStyle::parse_color(&style.background_color)
        .map_err(|e| QrError::Validation(e.to_string()))?;

    let modules = qr.to_colors();
    let qr_width = qr.width() as u32;
    let quiet_zone = style.quiet_zone;
    let total_modules = qr_width + 2 * quiet_zone;

    // Calculate module size (how many pixels per module)
    let module_size = style.size / total_modules;
    let image_size = module_size * total_modules;

    // Create image
    let mut img = RgbaImage::from_pixel(image_size, image_size, Rgba(bg_color));

    // Draw QR modules
    let fg_pixel = Rgba(fg_color);
    for y in 0..qr_width {
        for x in 0..qr_width {
            let idx = (y * qr_width + x) as usize;
            if modules[idx] == qrcode::Color::Dark {
                let px = (x + quiet_zone) * module_size;
                let py = (y + quiet_zone) * module_size;
                for dy in 0..module_size {
                    for dx in 0..module_size {
                        img.put_pixel(px + dx, py + dy, fg_pixel);
                    }
                }
            }
        }
    }

    // Overlay logo if provided
    if let Some(ref logo_b64) = style.logo_base64 {
        overlay_logo(&mut img, logo_b64, style.logo_size_percent)?;
    }

    // Encode to output format
    let mut buffer = Cursor::new(Vec::new());
    let output_format = match format {
        ImageFormat::Png => OutputFormat::Png,
        ImageFormat::Jpeg => OutputFormat::Jpeg,
        _ => OutputFormat::Png,
    };

    DynamicImage::ImageRgba8(img)
        .write_to(&mut buffer, format)
        .map_err(|e| QrError::Generation(format!("Failed to encode image: {}", e)))?;

    Ok(GenerateResult {
        data: buffer.into_inner(),
        content_type: output_format.content_type().to_string(),
        extension: output_format.extension().to_string(),
    })
}

/// Overlay a logo image in the center of the QR code
fn overlay_logo(img: &mut RgbaImage, logo_b64: &str, size_percent: u32) -> Result<(), QrError> {
    use base64::Engine;
    let logo_bytes = base64::engine::general_purpose::STANDARD
        .decode(logo_b64)
        .map_err(|e| QrError::Validation(format!("Invalid base64 logo data: {}", e)))?;

    let logo = image::load_from_memory(&logo_bytes)
        .map_err(|e| QrError::Validation(format!("Invalid logo image: {}", e)))?;

    let img_size = img.width();
    let logo_target_size = (img_size * size_percent) / 100;

    // Resize logo to fit
    let logo_resized = logo.resize_exact(
        logo_target_size,
        logo_target_size,
        image::imageops::FilterType::Lanczos3,
    );

    // Calculate center position
    let x_offset = (img_size - logo_target_size) / 2;
    let y_offset = (img_size - logo_target_size) / 2;

    // Draw a white background behind the logo for better readability
    let padding = 4u32;
    for y in
        y_offset.saturating_sub(padding)..=(y_offset + logo_target_size + padding).min(img_size - 1)
    {
        for x in x_offset.saturating_sub(padding)
            ..=(x_offset + logo_target_size + padding).min(img_size - 1)
        {
            img.put_pixel(x, y, Rgba([255, 255, 255, 255]));
        }
    }

    // Overlay the logo
    let logo_rgba = logo_resized.to_rgba8();
    for y in 0..logo_target_size.min(logo_rgba.height()) {
        for x in 0..logo_target_size.min(logo_rgba.width()) {
            let pixel = logo_rgba.get_pixel(x, y);
            if pixel[3] > 0 {
                // Only draw non-transparent pixels
                let dest_x = x_offset + x;
                let dest_y = y_offset + y;
                if dest_x < img_size && dest_y < img_size {
                    img.put_pixel(dest_x, dest_y, *pixel);
                }
            }
        }
    }

    Ok(())
}
