import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { commands, type Plugin, type PluginSpec } from "@/ipc/api";
import { FormActions } from "./FormActions";
import { SkillFields, type SkillDraft } from "./SkillFields";

/** What an installed skill says, to read it or change it. */
export function EditSkillForm({
  skill,
  spec,
  onDone,
}: {
  skill: Plugin;
  spec: Extract<PluginSpec, { kind: "skill" }>;
  onDone: () => void;
}) {
  const queryClient = useQueryClient();
  const { id: pluginId, name, description } = skill;
  const [draft, setDraft] = useState<SkillDraft>({
    name,
    description,
    content: spec.content,
    applies: spec.applies,
  });
  const save = useMutation({
    mutationFn: () => commands.updateSkillCommand({ pluginId, ...draft }),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: keys.plugins });
      onDone();
    },
  });
  return (
    <form
      aria-label={t("Edit {name}", { name })}
      className="flex flex-col gap-3 px-4 pt-1 pb-4"
      onSubmit={(event) => {
        event.preventDefault();
        save.mutate();
      }}
    >
      <SkillFields draft={draft} onChange={(change) => setDraft({ ...draft, ...change })} />
      {spec.files.length > 0 && (
        <p className="m-0 line-clamp-3 text-2xs text-muted-foreground">
          {t("Its files: {names}", { names: spec.files.join(", ") })}
        </p>
      )}
      <FormActions action={t("Save")} busy={save.isPending} error={save.error} onCancel={onDone} />
    </form>
  );
}
