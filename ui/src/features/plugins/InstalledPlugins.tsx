import { Plus } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { SectionLabel } from "@/components/section-label";
import { Button } from "@/components/ui/button";
import { ItemGroup } from "@/components/ui/item";
import type { Plugin } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { AddPluginForm } from "./AddPluginForm";
import { AddSkill } from "./AddSkill";
import { passes, type PluginFilter } from "./pluginFilter";
import { PluginRow } from "./PluginRow";
import type { PluginActions } from "./usePlugins";

/** The plugins of the tab that are installed, and the form that adds another of its kind. */
export function InstalledPlugins({
  plugins,
  filter,
  actions,
}: {
  /** `undefined` until they are loaded. */
  plugins?: Plugin[];
  filter: PluginFilter;
  actions: PluginActions;
}) {
  const [adding, setAdding] = useState(false);
  const ofKind = plugins?.filter((plugin) => plugin.spec.kind === filter.kind);
  const shown = ofKind?.filter((plugin) => passes(filter, plugin));
  return (
    <section aria-label={t("Installed plugins")} className="flex flex-col gap-2.5">
      <div className="flex flex-wrap items-center gap-2">
        <SectionLabel>{t("Installed")}</SectionLabel>
        <span className="text-xs text-muted-foreground">{ofKind?.length ?? 0}</span>
        <span className="flex-1" />
        <Button variant="outline" size="sm" onClick={() => setAdding(!adding)} aria-expanded={adding}>
          <Plus size={ICON.sm} />
          {t("Add your own")}
        </Button>
      </div>
      <Collapse open={adding}>
        <div className="rounded-lg border border-border bg-panel p-4">
          {filter.kind === "skill" ? (
            <AddSkill plugins={plugins ?? []} onDone={() => setAdding(false)} />
          ) : (
            <AddPluginForm
              key={filter.kind}
              kind={filter.kind}
              plugins={plugins ?? []}
              onDone={() => setAdding(false)}
            />
          )}
        </div>
      </Collapse>
      <ItemGroup>
        {shown?.map((plugin) => (
          <PluginRow key={plugin.id} plugin={plugin} plugins={plugins ?? []} actions={actions} />
        ))}
        {shown?.length === 0 && (
          <div role="listitem" className="px-4 py-3.5 text-sm text-muted-foreground">
            {ofKind?.length === 0
              ? t("None yet. Install one below or add your own.")
              : t("None of them matches.")}
          </div>
        )}
      </ItemGroup>
      <ErrorMessage error={actions.error} className="text-xs" />
    </section>
  );
}
