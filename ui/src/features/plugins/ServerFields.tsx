import { KeyRound, Plus, X } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { CheckboxItem } from "@/components/ui/checkbox";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { ICON } from "@/lib/icons";
import type { FieldsProps } from "./AddPluginForm";
import { isUrl, type ServerSetting } from "./pluginSpec";

/** How a server is run or reached, and the keys and settings it needs. */
export function ServerFields({ draft, onChange }: FieldsProps) {
  return (
    <>
      <Field label={t("Command or URL")}>
        <Input
          required
          value={draft.content}
          onChange={(event) => onChange({ content: event.target.value })}
          placeholder={t("npx -y @acme/mcp-server, or https://mcp.acme.com/mcp")}
          className="font-mono"
        />
      </Field>
      <SettingsList
        onTheWeb={isUrl(draft.content)}
        settings={draft.settings}
        onChange={(settings) => onChange({ settings })}
      />
    </>
  );
}

/** Variables of the environment for a command, headers for an address. */
function SettingsList({
  onTheWeb,
  settings,
  onChange,
}: {
  onTheWeb: boolean;
  settings: ServerSetting[];
  onChange: (settings: ServerSetting[]) => void;
}) {
  const title = onTheWeb ? t("Keys and headers") : t("Keys and environment variables");
  const add = () => {
    const id = Math.max(0, ...settings.map((setting) => setting.id)) + 1;
    onChange([...settings, { id, name: "", value: "", secret: true }]);
  };
  return (
    <div role="group" aria-label={title} className="flex flex-col gap-2">
      <span className="text-xs text-foreground-dim">{title}</span>
      {settings.map((setting) => (
        <SettingRow
          key={setting.id}
          example={onTheWeb ? { name: "Authorization", value: "Bearer …" } : { name: "API_KEY", value: "" }}
          setting={setting}
          onChange={(change) =>
            onChange(settings.map((other) => (other === setting ? { ...setting, ...change } : other)))
          }
          onRemove={() => onChange(settings.filter((other) => other !== setting))}
        />
      ))}
      <div className="flex items-center gap-3">
        <Button variant="outline" size="xs" onClick={add}>
          <Plus size={ICON.xs} />
          {onTheWeb ? t("Add a key or header") : t("Add a key or variable")}
        </Button>
        <span className="flex items-center gap-1.5 text-2xs text-muted-foreground">
          <KeyRound size={ICON.xs} aria-hidden />
          {t("Secret ones are saved in your system keychain.")}
        </span>
      </div>
    </div>
  );
}

/** One left blank is not sent; with only its name or its value, the form asks for the rest. */
function SettingRow({
  example,
  setting,
  onChange,
  onRemove,
}: {
  example: { name: string; value: string };
  setting: ServerSetting;
  onChange: (change: Partial<ServerSetting>) => void;
  onRemove: () => void;
}) {
  const { name, value, secret } = setting;
  return (
    <div className="flex items-center gap-2">
      <Input
        aria-label={t("Name of the key or variable")}
        required={!!value}
        // What an environment variable and a header can be called.
        pattern="[A-Za-z0-9_\-]+"
        autoFocus
        value={name}
        onChange={(event) => onChange({ name: event.target.value })}
        placeholder={example.name}
        className="w-52 font-mono"
      />
      <Input
        aria-label={t("Value of {name}", { name: name || example.name })}
        required={!!name}
        type={secret ? "password" : "text"}
        autoComplete="off"
        value={value}
        onChange={(event) => onChange({ value: event.target.value })}
        placeholder={example.value || t("Value")}
        className="flex-1 font-mono"
      />
      <CheckboxItem
        label={t("Secret")}
        checked={secret}
        onCheckedChange={(checked) => onChange({ secret: checked })}
      />
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Remove {name}", { name: name || example.name })}
        title={t("Remove")}
        onClick={onRemove}
      >
        <X size={ICON.sm} />
      </Button>
    </div>
  );
}
