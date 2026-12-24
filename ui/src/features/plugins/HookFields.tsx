import { msg, t } from "@/app/i18n";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";
import type { HookEvent, Plugin } from "@/ipc/api";
import type { FieldsProps } from "./AddPluginForm";
import { HOOK_EVENTS, hookEnv } from "./hookEvents";
import { filterOf } from "./hookTools";
import { ToolPicker } from "./ToolPicker";

/** How the field that narrows the calls is called, and what could go in it. */
const FILTERS = {
  command: { label: msg("Only if the command has (optional)"), example: "git push" },
  file: { label: msg("Only if the file has (optional)"), example: "*.ts, src/" },
  either: { label: msg("Only if the command or the file has (optional)"), example: "git push, *.ts, src/" },
};

/** When a hook runs, for what, and what it does. */
export function HookFields({ draft, plugins, onChange }: FieldsProps & { plugins: Plugin[] }) {
  const event = HOOK_EVENTS[draft.event];
  return (
    <>
      <div className="grid grid-cols-2 gap-3">
        <Field label={t("When")}>
          <NativeSelect
            value={draft.event}
            onChange={({ target }) => onChange({ event: target.value as HookEvent })}
            className="h-8"
          >
            {Object.entries(HOOK_EVENTS).map(([value, { label }]) => (
              <option key={value} value={value}>
                {t(label)}
              </option>
            ))}
          </NativeSelect>
        </Field>
        {event.aboutTool && (
          <ToolPicker tools={draft.tools} plugins={plugins} onChange={(tools) => onChange({ tools })} />
        )}
      </div>
      {event.aboutTool && <FilterField draft={draft} onChange={onChange} />}
      <Field
        label={t("Command to run")}
        hint={
          <>
            {event.hint && `${t(event.hint)} `}
            {t("In its environment: {names}.", { names: hookEnv(draft.event).join(", ") })}
          </>
        }
      >
        <Input
          required
          value={draft.content}
          onChange={({ target }) => onChange({ content: target.value })}
          placeholder={event.example}
          className="font-mono"
        />
      </Field>
    </>
  );
}

/** What the command or the file of the call must have, for the tools with one. */
function FilterField({ draft, onChange }: FieldsProps) {
  const filter = filterOf(draft.tools);
  if (!filter) return null;
  const { label, example } = FILTERS[filter];
  return (
    <Field
      label={t(label)}
      hint={t("A part of it is enough. With * it has to be the whole of it, * being anything.")}
    >
      <Input
        value={draft.pattern}
        onChange={({ target }) => onChange({ pattern: target.value })}
        placeholder={example}
        className="font-mono"
      />
    </Field>
  );
}
