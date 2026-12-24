import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { CheckboxItem } from "@/components/ui/checkbox";
import type { FoundSkill, Plugin } from "@/ipc/api";
import { toggled } from "@/lib/collections";

/** The skills of a repository or a folder, to choose the ones to install. */
export function FoundSkills({
  skills,
  plugins,
  chosen,
  onChoose,
}: {
  skills: FoundSkill[];
  plugins: Plugin[];
  /** The paths of the chosen ones. */
  chosen: ReadonlySet<string>;
  onChoose: (chosen: ReadonlySet<string>) => void;
}) {
  const installed = new Set(plugins.map((plugin) => plugin.source));
  const all = chosen.size === skills.length;
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-2 text-xs text-muted-foreground">
        <span className="flex-1">
          {skills.length === 1 ? t("1 skill found") : t("{count} skills found", { count: skills.length })}
        </span>
        <Button
          variant="link"
          size="xs"
          onClick={() => onChoose(new Set(all ? [] : skills.map((skill) => skill.path)))}
        >
          {all ? t("Choose none") : t("Choose all")}
        </Button>
      </div>
      <div
        role="group"
        aria-label={t("Skills found")}
        className="flex max-h-80 flex-col gap-px overflow-y-auto rounded-md border border-input bg-muted p-1"
      >
        {skills.map((skill) => (
          <CheckboxItem
            key={skill.path}
            label={skill.name}
            hint={
              <>
                {installed.has(skill.id) && (
                  <span className="text-status-done">{t("Installed: it will be updated.")} </span>
                )}
                {skill.description}
              </>
            }
            checked={chosen.has(skill.path)}
            onCheckedChange={() => onChoose(toggled(chosen, skill.path))}
          />
        ))}
      </div>
      <p className="m-0 text-2xs text-muted-foreground">
        {t("The agent follows what a skill says and can run its scripts: check who wrote it.")}
      </p>
    </div>
  );
}
