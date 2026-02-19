use clap::{Parser, Subcommand, ValueEnum};
use qr_core::{
    BulkItem, BulkRequest, EmailData, ErrorCorrectionLevel, GenerateRequest, OutputFormat,
    QrContent, QrStyle, VCardData, WiFiData, WiFiEncryption,
};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "qr-cli")]
#[command(
    about = "QR Code Generator CLI - Generate QR codes from URLs, text, vCards, WiFi, and email"
)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a QR code from a URL
    Url {
        /// The URL to encode
        url: String,

        #[command(flatten)]
        options: GenerateOptions,
    },

    /// Generate a QR code from plain text
    Text {
        /// The text to encode
        text: String,

        #[command(flatten)]
        options: GenerateOptions,
    },

    /// Generate a QR code from vCard contact info
    Vcard {
        /// First name
        #[arg(long)]
        first_name: String,

        /// Last name
        #[arg(long)]
        last_name: String,

        /// Organization
        #[arg(long)]
        org: Option<String>,

        /// Job title
        #[arg(long)]
        title: Option<String>,

        /// Phone number
        #[arg(long)]
        phone: Option<String>,

        /// Email address
        #[arg(long)]
        email: Option<String>,

        /// Website URL
        #[arg(long)]
        website: Option<String>,

        /// Address
        #[arg(long)]
        address: Option<String>,

        #[command(flatten)]
        options: GenerateOptions,
    },

    /// Generate a QR code for WiFi network
    Wifi {
        /// Network SSID
        #[arg(long)]
        ssid: String,

        /// Network password
        #[arg(long)]
        password: Option<String>,

        /// Encryption type
        #[arg(long, value_enum, default_value = "wpa")]
        encryption: CliWiFiEncryption,

        /// Hidden network
        #[arg(long, default_value = "false")]
        hidden: bool,

        #[command(flatten)]
        options: GenerateOptions,
    },

    /// Generate a QR code for an email
    Email {
        /// Recipient email address
        to: String,

        /// Email subject
        #[arg(long)]
        subject: Option<String>,

        /// Email body
        #[arg(long)]
        body: Option<String>,

        #[command(flatten)]
        options: GenerateOptions,
    },

    /// Generate multiple QR codes from a JSON file
    Bulk {
        /// Path to JSON file containing an array of generation requests
        input: PathBuf,

        /// Output directory for generated QR codes
        #[arg(short, long, default_value = ".")]
        output_dir: PathBuf,

        /// Generate a ZIP file instead of individual files
        #[arg(long)]
        zip: bool,
    },
}

#[derive(Parser)]
struct GenerateOptions {
    /// Output file path
    #[arg(short, long, default_value = "qrcode.png")]
    output: PathBuf,

    /// Output format
    #[arg(short, long, value_enum, default_value = "png")]
    format: CliOutputFormat,

    /// Image size in pixels
    #[arg(short, long, default_value = "512")]
    size: u32,

    /// Foreground color as hex (e.g. #000000)
    #[arg(long, default_value = "#000000")]
    fg_color: String,

    /// Background color as hex (e.g. #FFFFFF)
    #[arg(long, default_value = "#FFFFFF")]
    bg_color: String,

    /// Error correction level
    #[arg(long, value_enum, default_value = "medium")]
    ec_level: CliErrorCorrection,

    /// Quiet zone (margin) in modules
    #[arg(long, default_value = "2")]
    quiet_zone: u32,

    /// Path to logo image to embed in center
    #[arg(long)]
    logo: Option<PathBuf>,

    /// Logo size as percentage of QR code (1-40)
    #[arg(long, default_value = "20")]
    logo_size: u32,
}

#[derive(Clone, ValueEnum)]
enum CliOutputFormat {
    Png,
    Svg,
    Jpeg,
}

impl From<CliOutputFormat> for OutputFormat {
    fn from(f: CliOutputFormat) -> Self {
        match f {
            CliOutputFormat::Png => OutputFormat::Png,
            CliOutputFormat::Svg => OutputFormat::Svg,
            CliOutputFormat::Jpeg => OutputFormat::Jpeg,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum CliErrorCorrection {
    Low,
    Medium,
    Quartile,
    High,
}

impl From<CliErrorCorrection> for ErrorCorrectionLevel {
    fn from(ec: CliErrorCorrection) -> Self {
        match ec {
            CliErrorCorrection::Low => ErrorCorrectionLevel::Low,
            CliErrorCorrection::Medium => ErrorCorrectionLevel::Medium,
            CliErrorCorrection::Quartile => ErrorCorrectionLevel::Quartile,
            CliErrorCorrection::High => ErrorCorrectionLevel::High,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum CliWiFiEncryption {
    Wpa,
    Wep,
    None,
}

impl From<CliWiFiEncryption> for WiFiEncryption {
    fn from(e: CliWiFiEncryption) -> Self {
        match e {
            CliWiFiEncryption::Wpa => WiFiEncryption::WPA,
            CliWiFiEncryption::Wep => WiFiEncryption::WEP,
            CliWiFiEncryption::None => WiFiEncryption::None,
        }
    }
}

fn build_style(options: &GenerateOptions) -> QrStyle {
    use base64::Engine;

    let logo_base64 = options.logo.as_ref().and_then(|path| {
        fs::read(path)
            .ok()
            .map(|data| base64::engine::general_purpose::STANDARD.encode(&data))
    });

    QrStyle {
        size: options.size,
        foreground_color: options.fg_color.clone(),
        background_color: options.bg_color.clone(),
        quiet_zone: options.quiet_zone,
        logo_base64,
        logo_size_percent: options.logo_size,
    }
}

fn generate_and_save(content: QrContent, options: &GenerateOptions) {
    let request = GenerateRequest {
        content,
        format: options.format.clone().into(),
        error_correction: options.ec_level.clone().into(),
        style: build_style(options),
    };

    match qr_core::generator::generate(&request) {
        Ok(result) => {
            let output_path = &options.output;
            match fs::write(output_path, &result.data) {
                Ok(_) => {
                    println!(
                        "QR code generated successfully: {} ({} bytes)",
                        output_path.display(),
                        result.data.len()
                    );
                }
                Err(e) => {
                    eprintln!("Error writing file: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("Error generating QR code: {}", e);
            std::process::exit(1);
        }
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Url { url, options } => {
            generate_and_save(QrContent::Url(url), &options);
        }

        Commands::Text { text, options } => {
            generate_and_save(QrContent::Text(text), &options);
        }

        Commands::Vcard {
            first_name,
            last_name,
            org,
            title,
            phone,
            email,
            website,
            address,
            options,
        } => {
            let vcard = VCardData {
                first_name,
                last_name,
                organization: org,
                title,
                phone,
                email,
                website,
                address,
            };
            generate_and_save(QrContent::VCard(vcard), &options);
        }

        Commands::Wifi {
            ssid,
            password,
            encryption,
            hidden,
            options,
        } => {
            let wifi = WiFiData {
                ssid,
                password,
                encryption: encryption.into(),
                hidden,
            };
            generate_and_save(QrContent::WiFi(wifi), &options);
        }

        Commands::Email {
            to,
            subject,
            body,
            options,
        } => {
            let email = EmailData { to, subject, body };
            generate_and_save(QrContent::Email(email), &options);
        }

        Commands::Bulk {
            input,
            output_dir,
            zip,
        } => {
            let json_data = match fs::read_to_string(&input) {
                Ok(data) => data,
                Err(e) => {
                    eprintln!("Error reading input file: {}", e);
                    std::process::exit(1);
                }
            };

            let items: Vec<BulkItem> = match serde_json::from_str(&json_data) {
                Ok(items) => items,
                Err(e) => {
                    eprintln!("Error parsing JSON: {}", e);
                    std::process::exit(1);
                }
            };

            if zip {
                let bulk_req = BulkRequest { items };
                match qr_core::bulk::generate_bulk(&bulk_req) {
                    Ok(zip_data) => {
                        let zip_path = output_dir.join("qrcodes.zip");
                        match fs::write(&zip_path, &zip_data) {
                            Ok(_) => println!(
                                "Bulk ZIP generated: {} ({} bytes)",
                                zip_path.display(),
                                zip_data.len()
                            ),
                            Err(e) => {
                                eprintln!("Error writing ZIP: {}", e);
                                std::process::exit(1);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Error in bulk generation: {}", e);
                        std::process::exit(1);
                    }
                }
            } else {
                // Generate individual files
                fs::create_dir_all(&output_dir).ok();
                for item in &items {
                    match qr_core::generator::generate(&item.request) {
                        Ok(result) => {
                            let file_path =
                                output_dir.join(format!("{}.{}", item.name, result.extension));
                            match fs::write(&file_path, &result.data) {
                                Ok(_) => println!("Generated: {}", file_path.display()),
                                Err(e) => {
                                    eprintln!("Error writing {}: {}", file_path.display(), e)
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("Error generating {}: {}", item.name, e);
                        }
                    }
                }
            }
        }
    }
}
