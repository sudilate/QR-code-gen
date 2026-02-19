import { Component, createSignal, Show } from "solid-js";
import { bulkGenerate, defaultStyle } from "../api/client";
import type { BulkItem, QrContentType } from "../api/client";

const BulkUpload: Component = () => {
  const [loading, setLoading] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);
  const [success, setSuccess] = createSignal<string | null>(null);
  const [textInput, setTextInput] = createSignal("");

  const exampleJson = JSON.stringify(
    [
      {
        name: "example-1",
        content: { type: "Url", data: "https://example.com" },
        format: "Png",
        error_correction: "Medium",
        style: {
          size: 512,
          foreground_color: "#000000",
          background_color: "#FFFFFF",
          quiet_zone: 2,
          logo_size_percent: 20,
        },
      },
      {
        name: "example-2",
        content: { type: "Url", data: "https://github.com" },
        format: "Png",
        error_correction: "Medium",
        style: {
          size: 512,
          foreground_color: "#000000",
          background_color: "#FFFFFF",
          quiet_zone: 2,
          logo_size_percent: 20,
        },
      },
    ],
    null,
    2
  );

  const handleFileUpload = (e: Event) => {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = () => {
      setTextInput(reader.result as string);
    };
    reader.readAsText(file);
  };

  const handleGenerate = async () => {
    setError(null);
    setSuccess(null);
    setLoading(true);

    try {
      const input = textInput().trim();
      if (!input) {
        throw new Error("Please provide JSON input");
      }

      let items: BulkItem[];

      // Try parsing as full BulkItem array
      try {
        items = JSON.parse(input);
      } catch {
        // Try parsing as simple URL list (one per line)
        const lines = input
          .split("\n")
          .map((l) => l.trim())
          .filter((l) => l.length > 0);
        items = lines.map((url, i) => ({
          name: `qr-${i + 1}`,
          content: { type: "Url" as QrContentType, data: url },
          format: "Png" as const,
          error_correction: "Medium" as const,
          style: defaultStyle(),
        }));
      }

      if (!Array.isArray(items) || items.length === 0) {
        throw new Error("Input must be a non-empty array of items");
      }

      const blob = await bulkGenerate(items);

      // Download the ZIP
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "qrcodes.zip";
      a.click();
      URL.revokeObjectURL(url);

      setSuccess(`Generated ${items.length} QR codes. Download started.`);
    } catch (err: any) {
      setError(err.message || "Failed to generate bulk QR codes");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div class="card">
      <div class="card-title">Bulk Generation</div>
      <p
        style={{
          "font-size": "0.85rem",
          color: "var(--text-secondary)",
          "margin-bottom": "1rem",
        }}
      >
        Paste a JSON array of QR code items, or simple list of URLs (one per
        line). You'll receive a ZIP file with all generated QR codes.
      </p>

      <Show when={error()}>
        <div class="error-msg">{error()}</div>
      </Show>

      <Show when={success()}>
        <div
          style={{
            background: "rgba(34, 197, 94, 0.1)",
            border: "1px solid rgba(34, 197, 94, 0.3)",
            color: "var(--success)",
            padding: "0.75rem",
            "border-radius": "var(--radius)",
            "font-size": "0.85rem",
            "margin-bottom": "1rem",
          }}
        >
          {success()}
        </div>
      </Show>

      <div class="form-group">
        <label>Upload JSON file</label>
        <input type="file" accept=".json,.txt,.csv" onChange={handleFileUpload} />
      </div>

      <div class="form-group">
        <label>Or paste content below</label>
        <textarea
          rows={12}
          placeholder={`Paste URLs (one per line):\nhttps://example.com\nhttps://github.com\n\nOr paste JSON array:\n${exampleJson.substring(0, 100)}...`}
          value={textInput()}
          onInput={(e) => setTextInput(e.currentTarget.value)}
          style={{ "font-family": "monospace", "font-size": "0.8rem" }}
        />
      </div>

      <button
        class="btn btn-primary"
        onClick={handleGenerate}
        disabled={loading()}
      >
        <Show when={loading()} fallback="Generate & Download ZIP">
          <div class="loading-spinner" /> Generating...
        </Show>
      </button>
    </div>
  );
};

export default BulkUpload;
