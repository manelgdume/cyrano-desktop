import { t } from "@/app/i18n";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";
import type { SkillUse } from "@/ipc/api";
import type { PluginDraft } from "./pluginSpec";

export type SkillDraft = Pick<PluginDraft, "name" | "description" | "content" | "applies">;

/** What a skill is called, when it is used and what it says. */
export function SkillFields({
  draft,
  onChange,
}: {
  draft: SkillDraft;
  onChange: (change: Partial<SkillDraft>) => void;
}) {
  const always = draft.applies === "always";
  return (
    <>
      <div className="flex flex-wrap gap-3">
        <Field label={t("Name")} className="min-w-48 flex-1">
          <Input
            required
            maxLength={60}
            value={draft.name}
            onChange={({ target }) => onChange({ name: target.value })}
            placeholder={t("Name of the skill")}
          />
        </Field>
        <Field label={t("The agent reads it")} className="min-w-48 flex-1">
          <NativeSelect
            value={draft.applies}
            onChange={({ target }) => onChange({ applies: target.value as SkillUse })}
            className="h-8"
          >
            <option value="when_relevant">{t("When it needs it")}</option>
            <option value="always">{t("Always: in every prompt")}</option>
          </NativeSelect>
        </Field>
      </div>
      <Field
        label={always ? t("What it does (optional)") : t("When to use it")}
        hint={!always && t("It is all the agent knows of the skill until it reads it.")}
      >
        <Input
          required={!always}
          value={draft.description}
          onChange={({ target }) => onChange({ description: target.value })}
          placeholder={t("Use it to write or change tests")}
        />
      </Field>
      <Field label={t("Instructions")} hint={t("Markdown. Say what to do, step by step, and what to avoid.")}>
        <Textarea
          required
          rows={8}
          value={draft.content}
          onChange={({ target }) => onChange({ content: target.value })}
          placeholder={t("When you write tests in this repository, always…")}
          className="resize-y font-mono text-xs"
        />
      </Field>
    </>
  );
}
