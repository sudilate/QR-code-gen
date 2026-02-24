use qr_core::{ErrorCorrectionLevel, OutputFormat, QrContent, QrStyle};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Request body for single QR code generation
#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct GenerateApiRequest {
    /// Content to encode in the QR code
    pub content: ApiQrContent,

    /// Output image format (default: "Png")
    #[serde(default)]
    pub format: ApiOutputFormat,

    /// Error correction level (default: "Medium")
    #[serde(default)]
    pub error_correction: ApiErrorCorrection,

    /// Styling options
    #[serde(default)]
    pub style: ApiQrStyle,

    /// Trackable QR code generation (stores URL + creates short redirect)
    #[serde(default)]
    pub track: bool,
}

/// QR code content types
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(tag = "type", content = "data")]
pub enum ApiQrContent {
    Url(String),
    Text(String),
    VCard(ApiVCardData),
    WiFi(ApiWiFiData),
    Email(ApiEmailData),
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ApiVCardData {
    pub first_name: String,
    pub last_name: String,
    #[serde(default)]
    pub organization: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ApiWiFiData {
    pub ssid: String,
    #[serde(default = "default_wifi_encryption")]
    pub encryption: ApiWiFiEncryption,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub hidden: bool,
}

fn default_wifi_encryption() -> ApiWiFiEncryption {
    ApiWiFiEncryption::WPA
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub enum ApiWiFiEncryption {
    WPA,
    WEP,
    None,
}

impl Default for ApiWiFiEncryption {
    fn default() -> Self {
        Self::WPA
    }
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ApiEmailData {
    pub to: String,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
}

/// QR code styling options
#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ApiQrStyle {
    /// Size of the output image in pixels
    #[serde(default = "default_size")]
    pub size: u32,
    /// Foreground color as hex (e.g. "#000000")
    #[serde(default = "default_fg")]
    pub foreground_color: String,
    /// Background color as hex (e.g. "#FFFFFF")
    #[serde(default = "default_bg")]
    pub background_color: String,
    /// Quiet zone (margin) in modules
    #[serde(default = "default_quiet_zone")]
    pub quiet_zone: u32,
    /// Logo image as base64-encoded data
    #[serde(default)]
    pub logo_base64: Option<String>,
    /// Logo size as percentage of QR code (1-40)
    #[serde(default = "default_logo_size")]
    pub logo_size_percent: u32,
}

fn default_size() -> u32 {
    512
}
fn default_fg() -> String {
    "#000000".to_string()
}
fn default_bg() -> String {
    "#FFFFFF".to_string()
}
fn default_quiet_zone() -> u32 {
    2
}
fn default_logo_size() -> u32 {
    20
}

impl Default for ApiQrStyle {
    fn default() -> Self {
        Self {
            size: 512,
            foreground_color: "#000000".to_string(),
            background_color: "#FFFFFF".to_string(),
            quiet_zone: 2,
            logo_base64: None,
            logo_size_percent: 20,
        }
    }
}

/// Output format enum for API
#[derive(Debug, Deserialize, Serialize, ToSchema, Default)]
pub enum ApiOutputFormat {
    #[default]
    Png,
    Svg,
    Jpeg,
}

/// Error correction level for API
#[derive(Debug, Deserialize, Serialize, ToSchema, Default)]
pub enum ApiErrorCorrection {
    Low,
    #[default]
    Medium,
    Quartile,
    High,
}

/// Bulk generation request
#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct BulkApiRequest {
    pub items: Vec<BulkApiItem>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct BulkApiItem {
    /// Unique name/identifier for this QR code
    pub name: String,
    /// Content to encode
    pub content: ApiQrContent,
    /// Output format
    #[serde(default)]
    pub format: ApiOutputFormat,
    /// Error correction level
    #[serde(default)]
    pub error_correction: ApiErrorCorrection,
    /// Styling options
    #[serde(default)]
    pub style: ApiQrStyle,
}

/// Health check response
#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

/// Tracked QR response
#[derive(Debug, Serialize, ToSchema)]
pub struct TrackedQrResponse {
    pub code: String,
    pub redirect_url: String,
}

/// Tracked QR response with base64 payload
#[derive(Debug, Serialize, ToSchema)]
pub struct TrackedQrBase64Response {
    pub code: String,
    pub redirect_url: String,
    pub image: String,
    pub data_uri: String,
    pub content_type: String,
    pub size_bytes: usize,
}

/// Conversion functions from API types to core types
impl From<ApiQrContent> for QrContent {
    fn from(c: ApiQrContent) -> Self {
        match c {
            ApiQrContent::Url(url) => QrContent::Url(url),
            ApiQrContent::Text(text) => QrContent::Text(text),
            ApiQrContent::VCard(v) => QrContent::VCard(qr_core::VCardData {
                first_name: v.first_name,
                last_name: v.last_name,
                organization: v.organization,
                title: v.title,
                phone: v.phone,
                email: v.email,
                website: v.website,
                address: v.address,
            }),
            ApiQrContent::WiFi(w) => QrContent::WiFi(qr_core::WiFiData {
                ssid: w.ssid,
                encryption: match w.encryption {
                    ApiWiFiEncryption::WPA => qr_core::WiFiEncryption::WPA,
                    ApiWiFiEncryption::WEP => qr_core::WiFiEncryption::WEP,
                    ApiWiFiEncryption::None => qr_core::WiFiEncryption::None,
                },
                password: w.password,
                hidden: w.hidden,
            }),
            ApiQrContent::Email(e) => QrContent::Email(qr_core::EmailData {
                to: e.to,
                subject: e.subject,
                body: e.body,
            }),
        }
    }
}

impl From<ApiOutputFormat> for OutputFormat {
    fn from(f: ApiOutputFormat) -> Self {
        match f {
            ApiOutputFormat::Png => OutputFormat::Png,
            ApiOutputFormat::Svg => OutputFormat::Svg,
            ApiOutputFormat::Jpeg => OutputFormat::Jpeg,
        }
    }
}

impl From<ApiErrorCorrection> for ErrorCorrectionLevel {
    fn from(ec: ApiErrorCorrection) -> Self {
        match ec {
            ApiErrorCorrection::Low => ErrorCorrectionLevel::Low,
            ApiErrorCorrection::Medium => ErrorCorrectionLevel::Medium,
            ApiErrorCorrection::Quartile => ErrorCorrectionLevel::Quartile,
            ApiErrorCorrection::High => ErrorCorrectionLevel::High,
        }
    }
}

impl From<ApiQrStyle> for QrStyle {
    fn from(s: ApiQrStyle) -> Self {
        QrStyle {
            size: s.size,
            foreground_color: s.foreground_color,
            background_color: s.background_color,
            quiet_zone: s.quiet_zone,
            logo_base64: s.logo_base64,
            logo_size_percent: s.logo_size_percent,
        }
    }
}
