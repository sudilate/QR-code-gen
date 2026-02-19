import { Component, Show } from "solid-js";
import type {
  QrContentType,
  GenerateRequest,
  VCardData,
  WiFiData,
  EmailData,
  WiFiEncryption,
} from "../api/client";

interface Props {
  contentType: QrContentType;
  request: GenerateRequest;
  onUpdate: (request: GenerateRequest) => void;
}

const QrForm: Component<Props> = (props) => {
  const updateContent = (
    content: GenerateRequest["content"]
  ) => {
    props.onUpdate({ ...props.request, content });
  };

  return (
    <div>
      <Show when={props.contentType === "Url"}>
        <div class="form-group">
          <label>URL</label>
          <input
            type="url"
            placeholder="https://example.com"
            value={
              props.request.content.type === "Url"
                ? props.request.content.data
                : ""
            }
            onInput={(e) =>
              updateContent({ type: "Url", data: e.currentTarget.value })
            }
          />
        </div>
      </Show>

      <Show when={props.contentType === "Text"}>
        <div class="form-group">
          <label>Text</label>
          <textarea
            placeholder="Enter text to encode..."
            rows={4}
            value={
              props.request.content.type === "Text"
                ? props.request.content.data
                : ""
            }
            onInput={(e) =>
              updateContent({ type: "Text", data: e.currentTarget.value })
            }
          />
        </div>
      </Show>

      <Show when={props.contentType === "VCard"}>
        <VCardForm
          data={
            props.request.content.type === "VCard"
              ? props.request.content.data
              : {
                  first_name: "",
                  last_name: "",
                }
          }
          onChange={(data) => updateContent({ type: "VCard", data })}
        />
      </Show>

      <Show when={props.contentType === "WiFi"}>
        <WiFiForm
          data={
            props.request.content.type === "WiFi"
              ? props.request.content.data
              : {
                  ssid: "",
                  encryption: "WPA" as WiFiEncryption,
                  hidden: false,
                }
          }
          onChange={(data) => updateContent({ type: "WiFi", data })}
        />
      </Show>

      <Show when={props.contentType === "Email"}>
        <EmailForm
          data={
            props.request.content.type === "Email"
              ? props.request.content.data
              : { to: "" }
          }
          onChange={(data) => updateContent({ type: "Email", data })}
        />
      </Show>
    </div>
  );
};

const VCardForm: Component<{
  data: VCardData;
  onChange: (data: VCardData) => void;
}> = (props) => {
  const update = (field: keyof VCardData, value: string) => {
    props.onChange({ ...props.data, [field]: value || undefined });
  };

  return (
    <>
      <div class="form-row">
        <div class="form-group">
          <label>First Name *</label>
          <input
            type="text"
            placeholder="John"
            value={props.data.first_name}
            onInput={(e) => update("first_name", e.currentTarget.value)}
          />
        </div>
        <div class="form-group">
          <label>Last Name *</label>
          <input
            type="text"
            placeholder="Doe"
            value={props.data.last_name}
            onInput={(e) => update("last_name", e.currentTarget.value)}
          />
        </div>
      </div>
      <div class="form-row">
        <div class="form-group">
          <label>Organization</label>
          <input
            type="text"
            placeholder="Company Inc."
            value={props.data.organization ?? ""}
            onInput={(e) => update("organization", e.currentTarget.value)}
          />
        </div>
        <div class="form-group">
          <label>Title</label>
          <input
            type="text"
            placeholder="Software Engineer"
            value={props.data.title ?? ""}
            onInput={(e) => update("title", e.currentTarget.value)}
          />
        </div>
      </div>
      <div class="form-row">
        <div class="form-group">
          <label>Phone</label>
          <input
            type="tel"
            placeholder="+1 234 567 8900"
            value={props.data.phone ?? ""}
            onInput={(e) => update("phone", e.currentTarget.value)}
          />
        </div>
        <div class="form-group">
          <label>Email</label>
          <input
            type="email"
            placeholder="john@example.com"
            value={props.data.email ?? ""}
            onInput={(e) => update("email", e.currentTarget.value)}
          />
        </div>
      </div>
      <div class="form-group">
        <label>Website</label>
        <input
          type="url"
          placeholder="https://example.com"
          value={props.data.website ?? ""}
          onInput={(e) => update("website", e.currentTarget.value)}
        />
      </div>
    </>
  );
};

const WiFiForm: Component<{
  data: WiFiData;
  onChange: (data: WiFiData) => void;
}> = (props) => {
  return (
    <>
      <div class="form-group">
        <label>Network Name (SSID) *</label>
        <input
          type="text"
          placeholder="MyWiFiNetwork"
          value={props.data.ssid}
          onInput={(e) =>
            props.onChange({ ...props.data, ssid: e.currentTarget.value })
          }
        />
      </div>
      <div class="form-row">
        <div class="form-group">
          <label>Encryption</label>
          <select
            value={props.data.encryption}
            onChange={(e) =>
              props.onChange({
                ...props.data,
                encryption: e.currentTarget.value as WiFiEncryption,
              })
            }
          >
            <option value="WPA">WPA/WPA2</option>
            <option value="WEP">WEP</option>
            <option value="None">None (Open)</option>
          </select>
        </div>
        <div class="form-group">
          <label>Password</label>
          <input
            type="password"
            placeholder="Network password"
            value={props.data.password ?? ""}
            onInput={(e) =>
              props.onChange({
                ...props.data,
                password: e.currentTarget.value || undefined,
              })
            }
          />
        </div>
      </div>
      <div class="form-group">
        <div class="checkbox-group">
          <input
            type="checkbox"
            id="wifi-hidden"
            checked={props.data.hidden}
            onChange={(e) =>
              props.onChange({ ...props.data, hidden: e.currentTarget.checked })
            }
          />
          <label for="wifi-hidden">Hidden network</label>
        </div>
      </div>
    </>
  );
};

const EmailForm: Component<{
  data: EmailData;
  onChange: (data: EmailData) => void;
}> = (props) => {
  return (
    <>
      <div class="form-group">
        <label>Recipient Email *</label>
        <input
          type="email"
          placeholder="recipient@example.com"
          value={props.data.to}
          onInput={(e) =>
            props.onChange({ ...props.data, to: e.currentTarget.value })
          }
        />
      </div>
      <div class="form-group">
        <label>Subject</label>
        <input
          type="text"
          placeholder="Email subject"
          value={props.data.subject ?? ""}
          onInput={(e) =>
            props.onChange({
              ...props.data,
              subject: e.currentTarget.value || undefined,
            })
          }
        />
      </div>
      <div class="form-group">
        <label>Body</label>
        <textarea
          placeholder="Email body text..."
          rows={3}
          value={props.data.body ?? ""}
          onInput={(e) =>
            props.onChange({
              ...props.data,
              body: e.currentTarget.value || undefined,
            })
          }
        />
      </div>
    </>
  );
};

export default QrForm;
