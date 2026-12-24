import { msg } from "@/app/i18n";
import type { CatalogEntry, PluginCategory, SuggestedSkill } from "@/ipc/api";
import { groupBy } from "@/lib/collections";

/** The groups of the suggested plugins, in the order they are shown. Render through `t()`. */
export const CATEGORIES: Record<PluginCategory, string> = {
  code: msg("Development"),
  planning: msg("Planning and design"),
  design: msg("Design"),
  services: msg("Services"),
  databases: msg("Databases"),
  web_search: msg("Web search"),
  documentation: msg("Documentation and models"),
  workflow: msg("Way of working"),
};

export type Suggestion = CatalogEntry | SuggestedSkill;

/** The suggestions of each category that has any; without one, where there are too few to group. */
export function byCategory(suggestions: Suggestion[]): [PluginCategory | null, Suggestion[]][] {
  const groups = groupBy(suggestions, (suggestion) => suggestion.category);
  const order: (PluginCategory | null)[] = [...(Object.keys(CATEGORIES) as PluginCategory[]), null];
  return order.flatMap((category) => {
    const group = groups.get(category);
    return group ? [[category, group] as [PluginCategory | null, Suggestion[]]] : [];
  });
}
