import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { msg, t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { commands, type Plugin } from "@/ipc/api";
import { FormActions } from "./FormActions";
import { HookFields } from "./HookFields";
import { EMPTY_DRAFT, fromDraft, type PluginDraft, type PluginKind } from "./pluginSpec";
import { ServerFields } from "./ServerFields";
import { SkillFields } from "./SkillFields";

export type FieldsProps = { draft: PluginDraft; onChange: (change: Partial<PluginDraft>) => void };

const NAME_EXAMPLE = { mcp: msg("Name of the server"), hook: msg("Name of the hook") };

/** "Add your own": a plugin of that kind that is not in the lists. */
export function AddPluginForm({
  kind,
  plugins,
  onDone,
}: {
  kind: PluginKind;
  /** The ones installed. */
  plugins: Plugin[];
  onDone: () => void;
}) {
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState(EMPTY_DRAFT);
  const change = (part: Partial<PluginDraft>) => setDraft((current) => ({ ...current, ...part }));
  const add = useMutation({
    mutationFn: () =>
      commands.installPluginCommand({
        name: draft.name.trim(),
        description: draft.description.trim(),
        source: null,
        ...fromDraft(kind, draft),
      }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: keys.plugins });
      onDone();
    },
  });

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        add.mutate();
      }}
      className="flex flex-col gap-3"
    >
      {kind === "skill" ? (
        <SkillFields draft={draft} onChange={change} />
      ) : (
        <NameFields example={t(NAME_EXAMPLE[kind])} draft={draft} onChange={change} />
      )}
      {kind === "mcp" && <ServerFields draft={draft} onChange={change} />}
      {kind === "hook" && <HookFields draft={draft} plugins={plugins} onChange={change} />}
      <FormActions action={t("Install")} busy={add.isPending} error={add.error} onCancel={onDone} />
    </form>
  );
}

function NameFields({ example, draft, onChange }: FieldsProps & { example: string }) {
  return (
    <div className="flex flex-wrap gap-3">
      <Field label={t("Name")} className="w-52">
        <Input
          required
          maxLength={60}
          value={draft.name}
          onChange={(event) => onChange({ name: event.target.value })}
          placeholder={example}
        />
      </Field>
      <Field label={t("What it does (optional)")} className="min-w-48 flex-1">
        <Input
          value={draft.description}
          onChange={(event) => onChange({ description: event.target.value })}
        />
      </Field>
    </div>
  );
}
