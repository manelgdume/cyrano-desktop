import { useState } from "react";
import { t } from "@/app/i18n";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { Plugin } from "@/ipc/api";
import { AddPluginForm } from "./AddPluginForm";
import { ImportSkills } from "./ImportSkills";

/** "Add your own" skill: written here, or brought from where somebody keeps it. */
export function AddSkill({ plugins, onDone }: { plugins: Plugin[]; onDone: () => void }) {
  const [way, setWay] = useState<"write" | "import">("write");
  return (
    <div className="flex flex-col gap-4">
      <ToggleGroup aria-label={t("How to add it")} value={way} onValueChange={setWay} className="self-start">
        <ToggleGroupItem value="write">{t("Write it")}</ToggleGroupItem>
        <ToggleGroupItem value="import">{t("Import from GitHub or a folder")}</ToggleGroupItem>
      </ToggleGroup>
      {way === "write" ? (
        <AddPluginForm kind="skill" plugins={plugins} onDone={onDone} />
      ) : (
        <ImportSkills plugins={plugins} onDone={onDone} />
      )}
    </div>
  );
}
