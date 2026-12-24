import { t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { SectionLabel } from "@/components/section-label";
import type { Plugin } from "@/ipc/api";
import { CatalogCard } from "./CatalogCard";
import { byCategory, CATEGORIES, type Suggestion } from "./categories";
import { notInstalled, passes, type PluginFilter } from "./pluginFilter";
import { SkillCard } from "./SkillCard";
import { useCatalog } from "./useCatalog";
import type { PluginActions } from "./usePlugins";
import { MIN_SEARCH } from "./useRegistry";

/** The well-known servers and skills, and the app's own skills and hooks, that are not installed
 *  yet, by category. */
export function SuggestedPlugins({
  installed,
  filter,
  actions,
}: {
  installed: Plugin[];
  filter: PluginFilter;
  actions: PluginActions;
}) {
  const catalog = useCatalog();
  const all: Suggestion[] = [...(catalog.data?.skills ?? []), ...(catalog.data?.entries ?? [])];
  const suggestions = notInstalled(all, installed).filter((suggestion) => passes(filter, suggestion));
  const text = filter.text.trim();
  // The registry has its own results below.
  if (filter.kind === "mcp" && suggestions.length === 0 && text.length >= MIN_SEARCH) return null;

  return (
    <section aria-label={t("Suggested plugins")} className="flex flex-col gap-4">
      <SectionLabel>{filter.kind === "mcp" ? t("Popular") : t("Suggested")}</SectionLabel>
      <ErrorMessage error={catalog.error} className="text-xs" />
      {byCategory(suggestions).map(([category, group]) => (
        <SuggestionGroup
          key={category ?? "all"}
          title={category && t(CATEGORIES[category])}
          suggestions={group}
          actions={actions}
        />
      ))}
      {catalog.isSuccess && suggestions.length === 0 && (
        <p className="m-0 text-sm text-muted-foreground">
          {text ? t("None of them matches.") : t("You have installed them all.")}
        </p>
      )}
      {filter.kind === "mcp" && text.length < MIN_SEARCH && (
        <p className="m-0 text-sm text-muted-foreground">
          {t("Looking for another one? Type its name above to search the official MCP registry.")}
        </p>
      )}
    </section>
  );
}

function SuggestionGroup({
  title,
  suggestions,
  actions,
}: {
  title: string | null;
  suggestions: Suggestion[];
  actions: PluginActions;
}) {
  return (
    <div role="group" aria-label={title ?? t("Suggested")} className="flex flex-col gap-2.5">
      {title && <h3 className="m-0 text-sm font-medium text-foreground-dim">{title}</h3>}
      <div className="grid grid-cols-cards gap-3">
        {suggestions.map((suggestion) =>
          "spec" in suggestion ? (
            <CatalogCard
              key={suggestion.id}
              entry={suggestion}
              busy={actions.busy}
              onInstall={(values) => actions.install(suggestion, values)}
            />
          ) : (
            <SkillCard
              key={suggestion.id}
              skill={suggestion}
              busy={actions.busy}
              onInstall={() => actions.installSkills(suggestion.source, [suggestion.path])}
            />
          ),
        )}
      </div>
    </div>
  );
}
