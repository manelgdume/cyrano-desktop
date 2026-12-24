import { useQuery, type QueryClient } from "@tanstack/react-query";
import { commands } from "@/ipc/api";
import { keys } from "./keys";

/** The project's local branches, the checked-out one first; empty outside a git repository. */
export const useBranches = (projectId: string | null, enabled: boolean) =>
  useQuery({
    queryKey: projectId ? keys.branches(projectId) : keys.noGit("branches"),
    queryFn: () =>
      commands.listBranchesCommand({ projectId: projectId! }).then((response) => response.branches),
    enabled: !!projectId && enabled,
    staleTime: 10_000,
  });

/** Everything git for a project, after something may have changed it. */
export function refreshGit(queryClient: QueryClient, projectId: string) {
  void queryClient.invalidateQueries({ queryKey: keys.git(projectId) });
  void queryClient.invalidateQueries({ queryKey: keys.gitOutput });
}
