import { Component, createSignal, Show } from "solid-js";
import TypeSelector from "./components/TypeSelector";
import QrForm from "./components/QrForm";
import StyleOptions from "./components/StyleOptions";
import QrPreview from "./components/QrPreview";
import BulkUpload from "./components/BulkUpload";
import {
  generateQrBase64,
  generateQrBlob,
  defaultRequest,
} from "./api/client";
import type {
  QrContentType,
  GenerateRequest,
  GenerateBase64Response,
  OutputFormat,
} from "./api/client";

const App: Component = () => {
  const [activeTab, setActiveTab] = createSignal<"single" | "bulk">("single");
  const [contentType, setContentType] = createSignal<QrContentType>("Url");
  const [request, setRequest] = createSignal<GenerateRequest>(defaultRequest());
  const [result, setResult] = createSignal<GenerateBase64Response | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  const handleContentTypeChange = (type: QrContentType) => {
    setContentType(type);
    // Reset content based on type
    const current = request();
    let content: GenerateRequest["content"];
    switch (type) {
      case "Url":
        content = { type: "Url", data: "" };
        break;
      case "Text":
        content = { type: "Text", data: "" };
        break;
      case "VCard":
        content = {
          type: "VCard",
          data: { first_name: "", last_name: "" },
        };
        break;
      case "WiFi":
        content = {
          type: "WiFi",
          data: { ssid: "", encryption: "WPA", hidden: false },
        };
        break;
      case "Email":
        content = { type: "Email", data: { to: "" } };
        break;
    }
    setRequest({ ...current, content });
    setResult(null);
    setError(null);
  };

  const handleGenerate = async () => {
    setError(null);
    setLoading(true);

    try {
      const res = await generateQrBase64(request());
      setResult(res);
    } catch (err: any) {
      setError(err.message || "Failed to generate QR code");
    } finally {
      setLoading(false);
    }
  };

  const handleDownload = async (format: OutputFormat) => {
    try {
      const downloadReq = { ...request(), format };
      const blob = await generateQrBlob(downloadReq);
      const ext = format === "Png" ? "png" : format === "Svg" ? "svg" : "jpg";
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `qrcode.${ext}`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err: any) {
      setError(err.message || "Failed to download QR code");
    }
  };

  return (
    <div class="app-container">
      <header class="app-header">
        <h1>QR Code Generator</h1>
        <p>
          Generate QR codes for URLs, contacts, WiFi networks, and more
        </p>
      </header>

      {/* Main tab switcher */}
      <div class="tabs" style={{ "max-width": "300px", margin: "0 auto 2rem" }}>
        <button
          class={`tab-btn ${activeTab() === "single" ? "active" : ""}`}
          onClick={() => setActiveTab("single")}
        >
          Single
        </button>
        <button
          class={`tab-btn ${activeTab() === "bulk" ? "active" : ""}`}
          onClick={() => setActiveTab("bulk")}
        >
          Bulk
        </button>
      </div>

      <Show when={activeTab() === "single"}>
        <div class="main-layout">
          <div>
            {/* Content type selector */}
            <div class="card" style={{ "margin-bottom": "1.5rem" }}>
              <div class="card-title">Content</div>
              <TypeSelector
                activeType={contentType()}
                onSelect={handleContentTypeChange}
              />
              <QrForm
                contentType={contentType()}
                request={request()}
                onUpdate={setRequest}
              />
            </div>

            {/* Style options */}
            <div class="card">
              <div class="card-title">Customize</div>
              <StyleOptions request={request()} onUpdate={setRequest} />
            </div>
          </div>

          {/* Preview */}
          <QrPreview
            result={result()}
            loading={loading()}
            error={error()}
            request={request()}
            onGenerate={handleGenerate}
            onDownload={handleDownload}
          />
        </div>
      </Show>

      <Show when={activeTab() === "bulk"}>
        <BulkUpload />
      </Show>

      <footer class="app-footer">
        Built with Rust + Axum + SolidJS | API docs available at{" "}
        <a
          href="/api/docs"
          style={{ color: "var(--accent-light)" }}
          target="_blank"
        >
          /api/docs
        </a>
      </footer>
    </div>
  );
};

export default App;
