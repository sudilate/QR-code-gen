import { Component } from "solid-js";
import type {
  GenerateRequest,
  OutputFormat,
  ErrorCorrection,
  QrStyle,
} from "../api/client";

interface Props {
  request: GenerateRequest;
  onUpdate: (request: GenerateRequest) => void;
}

const StyleOptions: Component<Props> = (props) => {
  const updateStyle = (partial: Partial<QrStyle>) => {
    props.onUpdate({
      ...props.request,
      style: { ...props.request.style, ...partial },
    });
  };

  const handleLogoUpload = (e: Event) => {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = () => {
      const result = reader.result as string;
      // Remove the data:image/...;base64, prefix
      const base64 = result.split(",")[1];
      updateStyle({ logo_base64: base64 });
    };
    reader.readAsDataURL(file);
  };

  const removeLogo = () => {
    updateStyle({ logo_base64: undefined });
  };

  return (
    <div>
      <div class="section">
        <div class="section-title">Output Settings</div>
        <div class="form-row">
          <div class="form-group">
            <label>Format</label>
            <select
              value={props.request.format}
              onChange={(e) =>
                props.onUpdate({
                  ...props.request,
                  format: e.currentTarget.value as OutputFormat,
                })
              }
            >
              <option value="Png">PNG</option>
              <option value="Svg">SVG</option>
              <option value="Jpeg">JPEG</option>
            </select>
          </div>
          <div class="form-group">
            <label>Error Correction</label>
            <select
              value={props.request.error_correction}
              onChange={(e) =>
                props.onUpdate({
                  ...props.request,
                  error_correction: e.currentTarget.value as ErrorCorrection,
                })
              }
            >
              <option value="Low">Low (~7%)</option>
              <option value="Medium">Medium (~15%)</option>
              <option value="Quartile">Quartile (~25%)</option>
              <option value="High">High (~30%)</option>
            </select>
          </div>
        </div>
      </div>

      <div class="section">
        <div class="section-title">Appearance</div>
        <div class="form-row">
          <div class="form-group">
            <label>Foreground Color</label>
            <input
              type="color"
              value={props.request.style.foreground_color}
              onInput={(e) =>
                updateStyle({ foreground_color: e.currentTarget.value })
              }
            />
          </div>
          <div class="form-group">
            <label>Background Color</label>
            <input
              type="color"
              value={props.request.style.background_color}
              onInput={(e) =>
                updateStyle({ background_color: e.currentTarget.value })
              }
            />
          </div>
        </div>
        <div class="form-row">
          <div class="form-group">
            <label>Size (px): {props.request.style.size}</label>
            <input
              type="range"
              min="128"
              max="2048"
              step="64"
              value={props.request.style.size}
              onInput={(e) =>
                updateStyle({ size: parseInt(e.currentTarget.value) })
              }
            />
          </div>
          <div class="form-group">
            <label>Quiet Zone: {props.request.style.quiet_zone}</label>
            <input
              type="range"
              min="0"
              max="10"
              step="1"
              value={props.request.style.quiet_zone}
              onInput={(e) =>
                updateStyle({ quiet_zone: parseInt(e.currentTarget.value) })
              }
            />
          </div>
        </div>
      </div>

      <div class="section">
        <div class="section-title">Logo Overlay</div>
        <div class="logo-upload">
          <label class="btn btn-secondary btn-sm" style={{ cursor: "pointer" }}>
            {props.request.style.logo_base64
              ? "Change Logo"
              : "Upload Logo"}
            <input
              type="file"
              accept="image/*"
              onChange={handleLogoUpload}
            />
          </label>
          {props.request.style.logo_base64 && (
            <>
              <img
                class="logo-preview"
                src={`data:image/png;base64,${props.request.style.logo_base64}`}
                alt="Logo preview"
              />
              <button class="logo-remove" onClick={removeLogo}>
                Remove
              </button>
            </>
          )}
        </div>
        {props.request.style.logo_base64 && (
          <div class="form-group" style={{ "margin-top": "0.75rem" }}>
            <label>
              Logo Size: {props.request.style.logo_size_percent}%
            </label>
            <input
              type="range"
              min="5"
              max="40"
              step="1"
              value={props.request.style.logo_size_percent}
              onInput={(e) =>
                updateStyle({
                  logo_size_percent: parseInt(e.currentTarget.value),
                })
              }
            />
          </div>
        )}
      </div>
    </div>
  );
};

export default StyleOptions;
