import { KeyRound } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { CatalogEntry, CatalogInput, McpTransport } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { describeHook } from "./hookTools";
import { SuggestionCard } from "./SuggestionCard";

type InputValues = Record<string, string>;

/** A plugin to install; one with settings asks for them before it is installed. */
export function CatalogCard({
  entry,
  publisher,
  busy,
  onInstall,
}: {
  entry: CatalogEntry;
  /** Who it is from, for one the app does not vouch for. */
  publisher?: string;
  busy: boolean;
  onInstall: (values: InputValues) => void;
}) {
  const { spec, inputs } = entry;
  const [asking, setAsking] = useState(false);
  return (
    <SuggestionCard
      name={entry.name}
      description={entry.description}
      source={publisher ? null : entry.id}
      publisher={publisher}
      badge={spec.kind === "mcp" ? runsWith(spec.transport) : undefined}
      homepage={entry.homepage}
      action={
        !asking && (
          <Button size="xs" disabled={busy} onClick={() => (inputs.length ? setAsking(true) : onInstall({}))}>
            {inputs.length ? t("Set up") : t("Install")}
          </Button>
        )
      }
    >
      {spec.kind === "hook" && <p className="m-0 text-2xs text-muted-foreground">{describeHook(spec, [])}</p>}
      <SetupForm
        open={asking}
        inputs={inputs}
        busy={busy}
        onInstall={onInstall}
        onCancel={() => setAsking(false)}
      />
    </SuggestionCard>
  );
}

/** How a server runs: its local command (npx, uvx, docker) or "Remote". */
const runsWith = (transport: McpTransport) => (transport.type === "stdio" ? transport.command : t("Remote"));

/** What the plugin needs to work. What was typed stays when it is closed. */
function SetupForm({
  open,
  inputs,
  busy,
  onInstall,
  onCancel,
}: {
  open: boolean;
  inputs: CatalogInput[];
  busy: boolean;
  onInstall: (values: InputValues) => void;
  onCancel: () => void;
}) {
  const [values, setValues] = useState<InputValues>({});
  const incomplete = inputs.some(
    (input) => input.required && !(values[input.name] ?? input.default ?? "").trim(),
  );
  return (
    <Collapse open={open}>
      <form
        className="flex flex-col gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (!incomplete) onInstall(values);
        }}
      >
        {inputs.map((input) => (
          <SetupField
            key={input.name}
            input={input}
            value={values[input.name] ?? ""}
            onChange={(value) => setValues((all) => ({ ...all, [input.name]: value }))}
          />
        ))}
        {inputs.some((input) => input.secret) && (
          <p className="m-0 text-2xs text-muted-foreground">
            {t("Keys and tokens are saved in your system keychain.")}
          </p>
        )}
        <div className="flex justify-end gap-2">
          <Button variant="ghost" size="xs" onClick={onCancel}>
            {t("Cancel")}
          </Button>
          <Button type="submit" size="xs" disabled={busy || incomplete}>
            {t("Install")}
          </Button>
        </div>
      </form>
    </Collapse>
  );
}

function SetupField({
  input,
  value,
  onChange,
}: {
  input: CatalogInput;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex flex-col gap-1">
      <span className="flex items-center gap-1.5 font-mono text-xs text-foreground-dim">
        {input.secret && <KeyRound size={ICON.xs} aria-hidden />}
        {input.name}
        {!input.required && <span className="font-sans text-muted-foreground">{t("optional")}</span>}
      </span>
      <Input
        size="sm"
        type={input.secret ? "password" : "text"}
        autoComplete="off"
        // One left blank takes its default: the browser must not stop the form for it.
        required={input.required && !input.default}
        value={value}
        placeholder={input.default ?? ""}
        onChange={(event) => onChange(event.target.value)}
      />
      {input.description && <span className="text-2xs text-muted-foreground">{input.description}</span>}
    </label>
  );
}
