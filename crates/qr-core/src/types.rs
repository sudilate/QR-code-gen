use serde::{Deserialize, Serialize};

/// Supported QR code content types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum QrContent {
    /// Plain URL
    Url(String),

    /// Plain text
    Text(String),

    /// vCard contact information
    VCard(VCardData),

    /// WiFi network credentials
    WiFi(WiFiData),

    /// Email composition
    Email(EmailData),
}

impl QrContent {
    /// Encode the content into a string suitable for QR code generation
    pub fn encode(&self) -> String {
        match self {
            QrContent::Url(url) => url.clone(),
            QrContent::Text(text) => text.clone(),
            QrContent::VCard(vcard) => vcard.encode(),
            QrContent::WiFi(wifi) => wifi.encode(),
            QrContent::Email(email) => email.encode(),
        }
    }

    /// Validate the content
    pub fn validate(&self) -> Result<(), String> {
        match self {
            QrContent::Url(url) => {
                if url.is_empty() {
                    return Err("URL cannot be empty".to_string());
                }
                // Basic URL validation - must have a scheme or be a common pattern
                if !url.starts_with("http://")
                    && !url.starts_with("https://")
                    && !url.starts_with("ftp://")
                    && !url.contains('.')
                {
                    return Err("Invalid URL format".to_string());
                }
                Ok(())
            }
            QrContent::Text(text) => {
                if text.is_empty() {
                    return Err("Text cannot be empty".to_string());
                }
                if text.len() > 4296 {
                    return Err("Text too long for QR code (max 4296 bytes)".to_string());
                }
                Ok(())
            }
            QrContent::VCard(vcard) => {
                if vcard.first_name.is_empty() && vcard.last_name.is_empty() {
                    return Err("vCard must have at least a first or last name".to_string());
                }
                Ok(())
            }
            QrContent::WiFi(wifi) => {
                if wifi.ssid.is_empty() {
                    return Err("WiFi SSID cannot be empty".to_string());
                }
                Ok(())
            }
            QrContent::Email(email) => {
                if email.to.is_empty() {
                    return Err("Email recipient cannot be empty".to_string());
                }
                if !email.to.contains('@') {
                    return Err("Invalid email address".to_string());
                }
                Ok(())
            }
        }
    }
}

/// vCard contact data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VCardData {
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

impl VCardData {
    pub fn encode(&self) -> String {
        let mut vcard = String::new();
        vcard.push_str("BEGIN:VCARD\nVERSION:3.0\n");
        vcard.push_str(&format!("N:{};{}\n", self.last_name, self.first_name));
        vcard.push_str(&format!("FN:{} {}\n", self.first_name, self.last_name));

        if let Some(ref org) = self.organization {
            vcard.push_str(&format!("ORG:{}\n", org));
        }
        if let Some(ref title) = self.title {
            vcard.push_str(&format!("TITLE:{}\n", title));
        }
        if let Some(ref phone) = self.phone {
            vcard.push_str(&format!("TEL:{}\n", phone));
        }
        if let Some(ref email) = self.email {
            vcard.push_str(&format!("EMAIL:{}\n", email));
        }
        if let Some(ref website) = self.website {
            vcard.push_str(&format!("URL:{}\n", website));
        }
        if let Some(ref address) = self.address {
            vcard.push_str(&format!("ADR:{}\n", address));
        }

        vcard.push_str("END:VCARD");
        vcard
    }
}

/// WiFi network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WiFiData {
    pub ssid: String,
    #[serde(default = "default_wifi_encryption")]
    pub encryption: WiFiEncryption,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub hidden: bool,
}

fn default_wifi_encryption() -> WiFiEncryption {
    WiFiEncryption::WPA
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WiFiEncryption {
    WPA,
    WEP,
    None,
}

impl WiFiData {
    pub fn encode(&self) -> String {
        let enc = match self.encryption {
            WiFiEncryption::WPA => "WPA",
            WiFiEncryption::WEP => "WEP",
            WiFiEncryption::None => "nopass",
        };

        let password = self.password.as_deref().unwrap_or("");
        let hidden = if self.hidden { "H:true;" } else { "" };

        format!("WIFI:T:{};S:{};P:{};{};", enc, self.ssid, password, hidden)
    }
}

/// Email composition data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailData {
    pub to: String,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
}

impl EmailData {
    pub fn encode(&self) -> String {
        let mut mailto = format!("mailto:{}", self.to);
        let mut params = Vec::new();

        if let Some(ref subject) = self.subject {
            params.push(format!("subject={}", urlencoding(subject)));
        }
        if let Some(ref body) = self.body {
            params.push(format!("body={}", urlencoding(body)));
        }

        if !params.is_empty() {
            mailto.push('?');
            mailto.push_str(&params.join("&"));
        }

        mailto
    }
}

/// Simple URL encoding for mailto parameters
fn urlencoding(s: &str) -> String {
    s.replace(' ', "%20")
        .replace('&', "%26")
        .replace('=', "%3D")
        .replace('\n', "%0A")
}

/// Output image format for QR codes
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum OutputFormat {
    Png,
    Svg,
    Jpeg,
}

impl Default for OutputFormat {
    fn default() -> Self {
        OutputFormat::Png
    }
}

impl OutputFormat {
    pub fn content_type(&self) -> &'static str {
        match self {
            OutputFormat::Png => "image/png",
            OutputFormat::Svg => "image/svg+xml",
            OutputFormat::Jpeg => "image/jpeg",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            OutputFormat::Png => "png",
            OutputFormat::Svg => "svg",
            OutputFormat::Jpeg => "jpg",
        }
    }
}

/// Error correction level for QR codes
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub enum ErrorCorrectionLevel {
    /// ~7% of data can be restored
    Low,
    /// ~15% of data can be restored (default)
    #[default]
    Medium,
    /// ~25% of data can be restored
    Quartile,
    /// ~30% of data can be restored (best for logo embedding)
    High,
}

impl ErrorCorrectionLevel {
    pub fn to_qrcode_ec(&self) -> qrcode::EcLevel {
        match self {
            ErrorCorrectionLevel::Low => qrcode::EcLevel::L,
            ErrorCorrectionLevel::Medium => qrcode::EcLevel::M,
            ErrorCorrectionLevel::Quartile => qrcode::EcLevel::Q,
            ErrorCorrectionLevel::High => qrcode::EcLevel::H,
        }
    }
}
