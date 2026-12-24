import { Search } from "lucide-react";
import { useState } from "react";
import { msg, t } from "@/app/i18n";
import { Page } from "@/components/page";
import { Input } from "@/components/ui/input";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { ICON } from "@/lib/icons";
import { InstalledPlugins } from "./InstalledPlugins";
import type { PluginKind } from "./pluginSpec";
import { RegistryServers } from "./RegistryServers";
import { SuggestedPlugins } from "./SuggestedPlugins";
import { usePluginActions, usePlugins } from "./usePlugins";

const SEARCH_LABEL: Record<PluginKind, string> = {
  mcp: msg("Search MCP servers"),
  skill: msg("Search skills"),
  hook: msg("Search hooks"),
};

/** MCP servers, skills and hooks, each in its tab: those installed, and more to install. */
export function PluginsPage() {
  const [kind, setKind] = useState<PluginKind>("mcp");
  const [text, setText] = useState("");
  const plugins = usePlugins();
  const actions = usePluginActions();
  const filter = { kind, text };

  return (
    <Page title={t("Plugins")}>
      <div className="mx-auto flex max-w-page flex-col gap-7">
        <div className="flex flex-col gap-1.5">
          <h2 className="m-0 text-lg font-semibold">{t("Give your agents new tools")}</h2>
          <p className="m-0 text-foreground-subtle">
            {t("MCP servers, skills and hooks. They run on your machine, for the agents of every session.")}
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-3">
          <ToggleGroup aria-label={t("Plugin type")} value={kind} onValueChange={setKind}>
            <ToggleGroupItem value="mcp">{t("MCP servers")}</ToggleGroupItem>
            <ToggleGroupItem value="skill">{t("Skills")}</ToggleGroupItem>
            <ToggleGroupItem value="hook">{t("Hooks")}</ToggleGroupItem>
          </ToggleGroup>
          <SearchBox label={t(SEARCH_LABEL[kind])} value={text} onChange={setText} />
        </div>
        <InstalledPlugins plugins={plugins.data} filter={filter} actions={actions} />
        <SuggestedPlugins installed={plugins.data ?? []} filter={filter} actions={actions} />
        {kind === "mcp" && <RegistryServers installed={plugins.data ?? []} text={text} actions={actions} />}
      </div>
    </Page>
  );
}

function SearchBox({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex h-8 min-w-64 flex-1 items-center gap-2 rounded-md border border-input bg-muted px-2.5 text-muted-foreground">
      <Search size={ICON.sm} className="shrink-0" />
      <Input
        variant="ghost"
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={label}
      />
    </label>
  );
}
