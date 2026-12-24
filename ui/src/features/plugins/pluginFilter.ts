import type { CatalogEntry, Plugin, SuggestedSkill } from "@/ipc/api";
import type { PluginKind } from "./pluginSpec";

/** What the page is narrowed to. */
export interface PluginFilter {
  kind: PluginKind;
  text: string;
}

const kindOf = (plugin: Plugin | CatalogEntry | SuggestedSkill): PluginKind =>
  "spec" in plugin ? plugin.spec.kind : "skill";

export const passes = ({ kind, text }: PluginFilter, plugin: Plugin | CatalogEntry | SuggestedSkill) =>
  kindOf(plugin) === kind &&
  `${plugin.name} ${plugin.description}`.toLowerCase().includes(text.trim().toLowerCase());

/** The ones that are not installed yet, by where the plugins came from or by their name. */
export function notInstalled<T extends { id: string; name: string }>(entries: T[], installed: Plugin[]): T[] {
  const known = new Set(installed.flatMap((plugin) => [plugin.source, plugin.name.toLowerCase()]));
  return entries.filter((entry) => !known.has(entry.id) && !known.has(entry.name.toLowerCase()));
}
