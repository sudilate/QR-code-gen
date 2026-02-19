use serde::{Deserialize, Serialize};

/// Styling options for QR code rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrStyle {
    /// Size of the output image in pixels (width = height)
    #[serde(default = "default_size")]
    pub size: u32,

    /// Foreground color (QR modules) as hex string, e.g. "#000000"
    #[serde(default = "default_fg_color")]
    pub foreground_color: String,

    /// Background color as hex string, e.g. "#FFFFFF"
    #[serde(default = "default_bg_color")]
    pub background_color: String,

    /// Quiet zone (margin) in number of modules
    #[serde(default = "default_quiet_zone")]
    pub quiet_zone: u32,

    /// Optional logo image as base64-encoded data
    #[serde(default)]
    pub logo_base64: Option<String>,

    /// Logo size as percentage of QR code size (default 20%)
    #[serde(default = "default_logo_size_percent")]
    pub logo_size_percent: u32,
}

fn default_size() -> u32 {
    512
}

fn default_fg_color() -> String {
    "#000000".to_string()
}

fn default_bg_color() -> String {
    "#FFFFFF".to_string()
}

fn default_quiet_zone() -> u32 {
    2
}

fn default_logo_size_percent() -> u32 {
    20
}

impl Default for QrStyle {
    fn default() -> Self {
        Self {
            size: default_size(),
            foreground_color: default_fg_color(),
            background_color: default_bg_color(),
            quiet_zone: default_quiet_zone(),
            logo_base64: None,
            logo_size_percent: default_logo_size_percent(),
        }
    }
}

impl QrStyle {
    /// Parse a hex color string into RGBA components
    pub fn parse_color(hex: &str) -> Result<[u8; 4], String> {
        let hex = hex.trim_start_matches('#');

        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "Invalid hex color")?;
                let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "Invalid hex color")?;
                let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "Invalid hex color")?;
                Ok([r, g, b, 255])
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "Invalid hex color")?;
                let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "Invalid hex color")?;
                let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "Invalid hex color")?;
                let a = u8::from_str_radix(&hex[6..8], 16).map_err(|_| "Invalid hex color")?;
                Ok([r, g, b, a])
            }
            _ => Err(format!("Invalid hex color length: {}", hex.len())),
        }
    }

    /// Validate the style options
    pub fn validate(&self) -> Result<(), String> {
        if self.size < 64 {
            return Err("Size must be at least 64 pixels".to_string());
        }
        if self.size > 4096 {
            return Err("Size must be at most 4096 pixels".to_string());
        }
        Self::parse_color(&self.foreground_color)?;
        Self::parse_color(&self.background_color)?;
        if self.quiet_zone > 10 {
            return Err("Quiet zone must be at most 10 modules".to_string());
        }
        if self.logo_size_percent > 40 {
            return Err("Logo size must be at most 40% of QR code size".to_string());
        }
        Ok(())
    }
}
