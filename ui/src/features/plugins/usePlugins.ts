import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { commands, type CatalogEntry, type Plugin } from "@/ipc/api";
import { confirm } from "@/stores/confirm";
import { fromCatalog } from "./pluginSpec";

/** The plugins installed. */
export const usePlugins = () =>
  useQuery({
    queryKey: keys.plugins,
    queryFn: () => commands.listPluginsCommand().then((response) => response.plugins),
  });

export type PluginActions = ReturnType<typeof usePluginActions>;

/** What the page does to plugins, one thing at a time. */
export function usePluginActions() {
  const queryClient = useQueryClient();
  const act = useMutation({
    mutationFn: (command: () => Promise<unknown>) => command(),
    onSettled: () => queryClient.invalidateQueries({ queryKey: keys.plugins }),
  });

  return {
    busy: act.isPending,
    error: act.error,
    toggle: (pluginId: string, enabled: boolean) =>
      act.mutate(() => commands.togglePluginCommand({ pluginId, enabled })),
    restart: (pluginId: string) => act.mutate(() => commands.restartPluginCommand({ pluginId })),
    install: (entry: CatalogEntry, values: Record<string, string>) => {
      const { id: source, name, description } = entry;
      const { spec, secrets } = fromCatalog(entry, values);
      act.mutate(() => commands.installPluginCommand({ name, description, spec, source, secrets }));
    },
    /** Brings those skills of a repository, or their last version if they are here. */
    installSkills: (source: string, paths: string[]) =>
      act.mutate(() => commands.installSkillsCommand({ source, paths })),
    /** Its `source` is where it came from, `#` and its folder there. */
    updateSkill: async ({ name, source }: Plugin) => {
      const [, from = "", path = ""] = /^(.*)#(.*)$/.exec(source ?? "") ?? [];
      const sure = await confirm({
        title: t("Update {name}?", { name }),
        body: t(
          "Its text and files are replaced with the last version of {from}. Your changes to it are lost.",
          {
            from,
          },
        ),
        action: t("Update"),
      });
      if (sure) act.mutate(() => commands.installSkillsCommand({ source: from, paths: [path] }));
    },
    remove: async ({ id: pluginId, name }: Plugin) => {
      const sure = await confirm({
        title: t("Remove {name}?", { name }),
        body: t("Agents stop using it, and its settings and keys are deleted. You can install it again."),
        action: t("Remove"),
      });
      if (sure) act.mutate(() => commands.uninstallPluginCommand({ pluginId }));
    },
  };
}
