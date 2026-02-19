import { Component } from "solid-js";
import type { QrContentType } from "../api/client";

interface Props {
  activeType: QrContentType;
  onSelect: (type: QrContentType) => void;
}

const types: { value: QrContentType; label: string }[] = [
  { value: "Url", label: "URL" },
  { value: "Text", label: "Text" },
  { value: "VCard", label: "vCard" },
  { value: "WiFi", label: "WiFi" },
  { value: "Email", label: "Email" },
];

const TypeSelector: Component<Props> = (props) => {
  return (
    <div class="tabs">
      {types.map((t) => (
        <button
          class={`tab-btn ${props.activeType === t.value ? "active" : ""}`}
          onClick={() => props.onSelect(t.value)}
        >
          {t.label}
        </button>
      ))}
    </div>
  );
};

export default TypeSelector;
