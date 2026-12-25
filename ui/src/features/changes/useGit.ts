import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { keys, type Scope } from "@/app/queries/keys";
import { refreshGit } from "@/app/queries/git";
import { commands, type FileChange, type RepoStatus, type StageAction, type SyncAction } from "@/ipc/api";

export const useChanges = (scope: Scope | null) =>
  useQuery({
    queryKey: scope ? keys.changes(scope) : keys.noGit(),
    queryFn: () => commands.getChangesCommand(scope!).then((response) => response.status),
    enabled: !!scope,
    refetchInterval: 15_000,
    staleTime: 2_000,
  });

export const useGraph = (scope: Scope | null, enabled: boolean) =>
  useQuery({
    queryKey: scope ? keys.graph(scope) : keys.noGit("graph"),
    queryFn: () => commands.getGraphCommand({ ...scope!, limit: 50 }).then((response) => response.commits),
    enabled: !!scope && enabled,
  });

/** The files on disk or, with a branch, the ones it has. */
export const useFiles = (scope: Scope, branch: string | null) =>
  useQuery({
    queryKey: branch ? keys.branchFiles(scope, branch) : keys.files(scope),
    queryFn: () =>
      (branch
        ? commands.listBranchFilesCommand({ ...scope, branch })
        : commands.listFilesCommand(scope)
      ).then((response) => response.files),
  });

export const useBranchFile = (scope: Scope, branch: string, path: string) =>
  useQuery({
    queryKey: keys.branchFile(scope, branch, path),
    queryFn: () => commands.getBranchFileCommand({ ...scope, branch, path }),
  });

export const useFileView = (scope: Scope | null, path: string | null) =>
  useQuery({
    queryKey: scope && path ? keys.fileView(scope, path) : keys.noGit("file"),
    queryFn: () => commands.getFileViewCommand({ ...scope!, path: path! }),
    enabled: !!scope && !!path,
    staleTime: 0,
  });

export const usePullRequest = (scope: Scope | null) =>
  useQuery({
    queryKey: scope ? keys.pr(scope) : keys.noGit("pr"),
    queryFn: () => commands.getPullRequestCommand(scope!).then((response) => response.pullRequest),
    enabled: !!scope?.sessionId,
    staleTime: 60_000,
  });

export const useStashes = (scope: Scope, enabled: boolean) =>
  useQuery({
    queryKey: keys.stashes(scope),
    queryFn: () => commands.listStashesCommand(scope).then((response) => response.stashes),
    enabled,
  });

export type GitActions = ReturnType<typeof useGitActions>;

/** Git actions; each refreshes everything git for the project when it lands. */
export function useGitActions(scope: Scope | null) {
  const queryClient = useQueryClient();
  const refresh = () => {
    if (scope) refreshGit(queryClient, scope.projectId);
  };
  const refreshing = { onSettled: refresh };
  return {
    // Moves the files at once, rather than after git and a refresh of every git query: the row
    // slides to its new list as the button is pressed. Git's answer then replaces the guess.
    change: useMutation({
      mutationFn: (change: { action: StageAction; paths: string[] }) =>
        commands.changeFilesCommand({ ...scope!, ...change }).then((response) => response.status),
      onMutate: async (change) => {
        if (!scope) return undefined;
        const key = keys.changes(scope);
        await queryClient.cancelQueries({ queryKey: key });
        const before = queryClient.getQueryData<RepoStatus | null>(key);
        if (before)
          queryClient.setQueryData(key, {
            ...before,
            changes: changesAfter(before.changes, change.action, change.paths),
          });
        return { before };
      },
      onSuccess: (status) => {
        if (scope) queryClient.setQueryData(keys.changes(scope), status);
      },
      onError: (_e, _v, context) => {
        if (scope && context?.before) queryClient.setQueryData(keys.changes(scope), context.before);
        refresh();
      },
      // No refresh when it lands: the backend announces the change, which refreshes git once.
    }),
    commit: useMutation({
      mutationFn: (commit: {
        message: string;
        all: boolean;
        amend: boolean;
        signoff: boolean;
        push: boolean;
      }) => commands.commitChangesCommand({ ...scope!, ...commit }),
      ...refreshing,
    }),
    undo: useMutation({ mutationFn: () => commands.undoCommitCommand(scope!), ...refreshing }),
    sync: useMutation({
      mutationFn: (action: SyncAction) =>
        commands.syncBranchCommand({ ...scope!, action }).then((response) => response.status),
      ...refreshing,
    }),
    /** Switches the project folder to a branch, or creates it there. */
    branch: useMutation({
      mutationFn: (target: { branch: string; create: boolean }) =>
        commands
          .switchBranchCommand({ projectId: scope!.projectId, ...target })
          .then((response) => response.status),
      ...refreshing,
    }),
    pr: useMutation({
      mutationFn: (pullRequest: { title: string; body: string }) =>
        commands
          .createPullRequestCommand({ ...scope!, ...pullRequest })
          .then((response) => response.pullRequest),
      ...refreshing,
    }),
    save: useMutation({
      mutationFn: (file: { path: string; content: string }) =>
        commands.saveFileCommand({ ...scope!, ...file }),
      ...refreshing,
    }),
  };
}

/** A new file is untracked (`U`) until it is staged, and added (`A`) from then on. */
function kindAfter(kind: string, toStaged: boolean): string {
  if (toStaged) return kind === "U" ? "A" : kind;
  return kind === "A" ? "U" : kind;
}

/** What staging, unstaging or discarding `paths` (all, when empty) will most likely leave. */
function changesAfter(changes: FileChange[], action: StageAction, paths: string[]): FileChange[] {
  const hits = (change: FileChange) => paths.length === 0 || paths.includes(change.path);
  if (action === "discard") return changes.filter((change) => change.staged || !hits(change));
  const toStaged = action === "stage";
  const moving = changes.filter((change) => change.staged !== toStaged && hits(change));
  if (moving.length === 0) return changes;
  const kept = changes.filter((change) => !moving.includes(change));
  for (const moved of moving) {
    const index = kept.findIndex((change) => change.path === moved.path && change.staged === toStaged);
    const kind = kindAfter(moved.kind, toStaged);
    if (index >= 0) {
      const merged = kept[index]!;
      kept[index] = { ...merged, added: merged.added + moved.added, removed: merged.removed + moved.removed };
    } else kept.push({ ...moved, kind, staged: toStaged });
  }
  return kept;
}
