import { Component, Show } from "solid-js";
import type { GenerateRequest, GenerateBase64Response } from "../api/client";

interface Props {
  result: GenerateBase64Response | null;
  loading: boolean;
  error: string | null;
  request: GenerateRequest;
  onGenerate: () => void;
  onDownload: (format: "Png" | "Svg" | "Jpeg") => void;
}

const QrPreview: Component<Props> = (props) => {
  return (
    <div class="card preview-card">
      <div class="card-title">Preview</div>

      <Show when={props.error}>
        <div class="error-msg">{props.error}</div>
      </Show>

      <div class="preview-area">
        <Show
          when={props.result}
          fallback={
            <div class="preview-placeholder">
              <Show
                when={props.loading}
                fallback={<p>Enter content and click Generate to see your QR code</p>}
              >
                <div class="loading-spinner" />
                <p style={{ "margin-top": "0.5rem" }}>Generating...</p>
              </Show>
            </div>
          }
        >
          <img src={props.result!.data_uri} alt="Generated QR Code" />
        </Show>
      </div>

      <button
        class="btn btn-primary"
        onClick={props.onGenerate}
        disabled={props.loading}
      >
        <Show when={props.loading} fallback="Generate QR Code">
          <div class="loading-spinner" /> Generating...
        </Show>
      </button>

      <Show when={props.result}>
        <div class="download-buttons" style={{ "margin-top": "0.75rem" }}>
          <button
            class="btn btn-secondary btn-sm"
            onClick={() => props.onDownload("Png")}
          >
            PNG
          </button>
          <button
            class="btn btn-secondary btn-sm"
            onClick={() => props.onDownload("Svg")}
          >
            SVG
          </button>
          <button
            class="btn btn-secondary btn-sm"
            onClick={() => props.onDownload("Jpeg")}
          >
            JPEG
          </button>
        </div>
        <div class="qr-info">
          {props.result!.content_type} | {(props.result!.size_bytes / 1024).toFixed(1)} KB
        </div>
      </Show>
    </div>
  );
};

export default QrPreview;
