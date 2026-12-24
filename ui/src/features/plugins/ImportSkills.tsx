import { useMutation, useQueryClient } from "@tanstack/react-query";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { commands, type Plugin } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { FormActions } from "./FormActions";
import { FoundSkills } from "./FoundSkills";

/** Brings skills from a repository or a folder: first says where, then chooses which. */
export function ImportSkills({ plugins, onDone }: { plugins: Plugin[]; onDone: () => void }) {
  const queryClient = useQueryClient();
  const [source, setSource] = useState("");
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const find = useMutation({
    mutationFn: (from: string) => commands.findSkillsCommand({ source: from }).then((found) => found.skills),
    // With only one there is nothing to choose.
    onSuccess: (skills) => setChosen(new Set(skills.length === 1 ? [skills[0]!.path] : [])),
  });
  const install = useMutation({
    mutationFn: (from: string) => commands.installSkillsCommand({ source: from, paths: [...chosen] }),
    onSettled: () => queryClient.invalidateQueries({ queryKey: keys.plugins }),
    onSuccess: onDone,
  });
  const chooseFolder = async () => {
    const folder = await open({ directory: true, multiple: false, title: t("Folder with skills") });
    if (typeof folder !== "string") return;
    setSource(folder);
    find.mutate(folder);
  };

  return (
    <div className="flex flex-col gap-3">
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          find.mutate(source.trim());
        }}
      >
        <div className="flex items-end gap-2">
          <Field label={t("Where they are")} className="flex-1">
            <Input
              required
              value={source}
              onChange={(event) => setSource(event.target.value)}
              placeholder="anthropics/skills"
              className="font-mono"
            />
          </Field>
          <Button variant="outline" onClick={() => void chooseFolder()} className="h-8">
            <FolderOpen size={ICON.sm} />
            {t("Choose folder…")}
          </Button>
          <Button type="submit" variant="outline" disabled={find.isPending} className="h-8">
            {find.isPending ? t("Looking…") : t("Find skills")}
          </Button>
        </div>
        <p className="m-0 text-2xs text-muted-foreground">
          {t(
            "A GitHub repository, any git address or a folder. A skill is a folder with a SKILL.md, the format of Claude, Codex and others.",
          )}
        </p>
      </form>
      <ErrorMessage error={find.error} className="text-xs" />
      <form
        className="flex flex-col gap-3"
        onSubmit={(event) => {
          event.preventDefault();
          if (find.variables) install.mutate(find.variables);
        }}
      >
        {find.data && (
          <FoundSkills skills={find.data} plugins={plugins} chosen={chosen} onChoose={setChosen} />
        )}
        <FormActions
          action={installLabel(chosen.size)}
          busy={install.isPending || find.isPending}
          disabled={chosen.size === 0}
          error={install.error}
          onCancel={onDone}
        />
      </form>
    </div>
  );
}

function installLabel(count: number): string {
  if (count === 0) return t("Install");
  return count === 1 ? t("Install 1 skill") : t("Install {count} skills", { count });
}
