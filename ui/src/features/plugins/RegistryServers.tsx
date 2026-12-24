import { openUrl } from "@tauri-apps/plugin-opener";
import { t, tx } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { SectionLabel } from "@/components/section-label";
import { Button } from "@/components/ui/button";
import { errorMessage, type CatalogEntry, type Plugin } from "@/ipc/api";
import { CatalogCard } from "./CatalogCard";
import { notInstalled } from "./pluginFilter";
import { useCatalog } from "./useCatalog";
import type { PluginActions } from "./usePlugins";
import { useRegistry } from "./useRegistry";

/** What the official registry has with that text in its name: only while something is searched. */
export function RegistryServers({
  installed,
  text,
  actions,
}: {
  installed: Plugin[];
  text: string;
  actions: PluginActions;
}) {
  const { search, registry } = useRegistry(text);
  const suggested = new Set(useCatalog().data?.entries.map((entry) => entry.id));
  if (search === null) return null;
  const found = uniqueById((registry.data?.pages ?? []).flatMap((page) => page.entries));
  const entries = notInstalled(found, installed).filter((entry) => !suggested.has(entry.id));

  return (
    <section aria-label={t("MCP registry")} className="flex flex-col gap-2.5">
      <div className="flex flex-col gap-1">
        <SectionLabel>{t("More in the registry")}</SectionLabel>
        <p className="m-0 text-xs text-muted-foreground">
          {tx("Anyone can publish in the {registry}: check who is behind a server before you install it.", {
            registry: <RegistryLink />,
          })}
        </p>
      </div>
      <ErrorMessage
        error={registry.error && `${t("Could not load the registry:")} ${errorMessage(registry.error)}`}
        className="text-xs"
      />
      <div className="grid grid-cols-cards gap-3">
        {entries.map((entry) => (
          <CatalogCard
            key={entry.id}
            entry={entry}
            publisher={entry.id}
            busy={actions.busy}
            onInstall={(values) => actions.install(entry, values)}
          />
        ))}
      </div>
      {registry.isPending && (
        <p className="m-0 text-sm text-muted-foreground">{t("Searching the registry…")}</p>
      )}
      {registry.isSuccess && entries.length === 0 && !registry.hasNextPage && (
        <p className="m-0 text-sm text-muted-foreground">
          {t("Nothing else in the registry for “{search}”.", { search })}
        </p>
      )}
      {registry.hasNextPage && (
        <Button
          variant="outline"
          size="sm"
          disabled={registry.isFetchingNextPage}
          onClick={() => void registry.fetchNextPage()}
          className="self-center"
        >
          {registry.isFetchingNextPage ? t("Loading…") : t("Load more")}
        </Button>
      )}
    </section>
  );
}

function RegistryLink() {
  return (
    <Button
      variant="link"
      size="xs"
      onClick={() => void openUrl("https://registry.modelcontextprotocol.io")}
      className="px-0"
    >
      {t("official MCP Registry")}
    </Button>
  );
}

function uniqueById(entries: CatalogEntry[]): CatalogEntry[] {
  const seen = new Set<string>();
  return entries.filter((entry) => !seen.has(entry.id) && seen.add(entry.id));
}
