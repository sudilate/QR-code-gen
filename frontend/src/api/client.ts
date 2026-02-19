const API_BASE = "";

export type QrContentType = "Url" | "Text" | "VCard" | "WiFi" | "Email";
export type OutputFormat = "Png" | "Svg" | "Jpeg";
export type ErrorCorrection = "Low" | "Medium" | "Quartile" | "High";
export type WiFiEncryption = "WPA" | "WEP" | "None";

export interface QrStyle {
  size: number;
  foreground_color: string;
  background_color: string;
  quiet_zone: number;
  logo_base64?: string;
  logo_size_percent: number;
}

export interface VCardData {
  first_name: string;
  last_name: string;
  organization?: string;
  title?: string;
  phone?: string;
  email?: string;
  website?: string;
  address?: string;
}

export interface WiFiData {
  ssid: string;
  encryption: WiFiEncryption;
  password?: string;
  hidden: boolean;
}

export interface EmailData {
  to: string;
  subject?: string;
  body?: string;
}

export interface GenerateRequest {
  content:
    | { type: "Url"; data: string }
    | { type: "Text"; data: string }
    | { type: "VCard"; data: VCardData }
    | { type: "WiFi"; data: WiFiData }
    | { type: "Email"; data: EmailData };
  format: OutputFormat;
  error_correction: ErrorCorrection;
  style: QrStyle;
}

export interface GenerateBase64Response {
  image: string;
  data_uri: string;
  content_type: string;
  size_bytes: number;
}

export interface BulkItem {
  name: string;
  content: GenerateRequest["content"];
  format: OutputFormat;
  error_correction: ErrorCorrection;
  style: QrStyle;
}

export async function generateQrBase64(
  request: GenerateRequest
): Promise<GenerateBase64Response> {
  const res = await fetch(`${API_BASE}/api/generate/base64`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });

  if (!res.ok) {
    const error = await res.json();
    throw new Error(error.error || "Failed to generate QR code");
  }

  return res.json();
}

export async function generateQrBlob(
  request: GenerateRequest
): Promise<Blob> {
  const res = await fetch(`${API_BASE}/api/generate`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(request),
  });

  if (!res.ok) {
    const error = await res.json();
    throw new Error(error.error || "Failed to generate QR code");
  }

  return res.blob();
}

export async function bulkGenerate(items: BulkItem[]): Promise<Blob> {
  const res = await fetch(`${API_BASE}/api/bulk`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ items }),
  });

  if (!res.ok) {
    const error = await res.json();
    throw new Error(error.error || "Failed to generate bulk QR codes");
  }

  return res.blob();
}

export function defaultStyle(): QrStyle {
  return {
    size: 512,
    foreground_color: "#000000",
    background_color: "#FFFFFF",
    quiet_zone: 2,
    logo_size_percent: 20,
  };
}

export function defaultRequest(): GenerateRequest {
  return {
    content: { type: "Url", data: "" },
    format: "Png",
    error_correction: "Medium",
    style: defaultStyle(),
  };
}
