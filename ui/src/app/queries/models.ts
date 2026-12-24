import { useQuery, type QueryClient } from "@tanstack/react-query";
import { commands } from "@/ipc/api";
import { keys, type ModelSet } from "./keys";

export const useProviders = () =>
  useQuery({
    queryKey: keys.providers,
    queryFn: () => commands.listProvidersCommand().then((response) => response.providers),
  });

export const useModels = (which: ModelSet = "offered") =>
  useQuery({
    queryKey: keys.models(which),
    queryFn: () =>
      commands
        .listModelsCommand({ all: which === "all", refresh: false })
        .then((response) => response.models),
    staleTime: 5 * 60_000,
  });

/** The providers and the models they give, after a key was saved or removed. */
export function refreshProviders(queryClient: QueryClient) {
  void queryClient.invalidateQueries({ queryKey: keys.providers });
  void queryClient.invalidateQueries({ queryKey: keys.allModels });
}
