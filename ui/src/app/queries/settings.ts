import { useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { commands, type AgentMode, type Settings, type SettingsPatch } from "@/ipc/api";
import { applyChange } from "@/ipc/change";
import { keys } from "./keys";

export const useAppInfo = () =>
  useQuery({ queryKey: keys.appInfo, queryFn: () => commands.getAppInfoCommand(), staleTime: Infinity });

export const useSettings = () =>
  useQuery({
    queryKey: keys.settings,
    queryFn: () => commands.getSettingsCommand().then((response) => response.settings),
  });

export const usePermissionModes = () =>
  useQuery({
    queryKey: keys.permissionModes,
    queryFn: () => commands.listPermissionModesCommand().then((response) => response.modes),
    staleTime: Infinity,
  });

/** Keeps the settings the backend saved, and asks again for the models, which depend on them. */
export function storeSettings(queryClient: QueryClient, settings: Settings) {
  queryClient.setQueryData(keys.settings, settings);
  return queryClient.invalidateQueries({ queryKey: keys.allModels });
}

/** Each mode's prompt, with the ones that change. */
function applyModesPatch(
  modes: Settings["agentModes"],
  patch: SettingsPatch["agentModes"],
): Settings["agentModes"] {
  const next = { ...modes };
  for (const mode of Object.keys(modes) as AgentMode[]) {
    const changed = patch?.[mode];
    if (changed) next[mode] = { prompt: changed.prompt ?? null };
  }
  return next;
}

/** `settings` as they will be once `patch` is stored. */
export function applyPatch(settings: Settings, patch: SettingsPatch): Settings {
  return {
    profileName: applyChange(settings.profileName, patch.profileName),
    theme: patch.theme ?? settings.theme,
    language: patch.language ?? settings.language,
    permissionMode: patch.permissionMode ?? settings.permissionMode,
    maxParallelAgents: patch.maxParallelAgents ?? settings.maxParallelAgents,
    worktreePerAgent: patch.worktreePerAgent ?? settings.worktreePerAgent,
    defaultModel: applyChange(settings.defaultModel, patch.defaultModel),
    effort: patch.effort ?? settings.effort,
    hiddenModels: patch.hiddenModels ?? settings.hiddenModels,
    localServers: patch.localServers ?? settings.localServers,
    customEndpoints: patch.customEndpoints ?? settings.customEndpoints,
    agentModes: applyModesPatch(settings.agentModes, patch.agentModes),
  };
}

/** Saves only the settings that change, so two screens saving at once never undo each other. */
export function useUpdateSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (patch: SettingsPatch) =>
      commands.updateSettingsCommand({ patch }).then((response) => response.settings),
    onMutate: async (patch) => {
      await queryClient.cancelQueries({ queryKey: keys.settings });
      const previous = queryClient.getQueryData<Settings>(keys.settings);
      if (previous) queryClient.setQueryData(keys.settings, applyPatch(previous, patch));
      return { previous };
    },
    onError: (_error, _patch, context) =>
      context?.previous && queryClient.setQueryData(keys.settings, context.previous),
    onSuccess: (saved) => storeSettings(queryClient, saved),
  });
}
