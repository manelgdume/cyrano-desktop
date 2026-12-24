import type { Scope } from "@/app/queries/keys";
import { useBranchActions } from "./useBranchActions";
import { useBranchSyncActions } from "./useBranchSyncActions";
import type { Run } from "./useGitCommand";
import { useOperationActions } from "./useOperationActions";
import { useRemoteActions } from "./useRemoteActions";
import { useStashActions } from "./useStashActions";
import { useTagActions } from "./useTagActions";
import { useWorktreeActions } from "./useWorktreeActions";

/** Actions on branches, remotes, tags, stashes and worktrees that first ask which one, or for a
 *  name. Those that can lose work ask again before doing it. */
export function useRepositoryActions(scope: Scope, currentBranch: string | null, run: Run) {
  const branch = useBranchActions(scope, currentBranch, run);
  const branchSync = useBranchSyncActions(scope, run);
  return {
    branch: { ...branch, ...branchSync },
    operation: useOperationActions(scope, run),
    remote: useRemoteActions(scope, run),
    tag: useTagActions(scope, run),
    stash: useStashActions(scope, run),
    worktree: useWorktreeActions(scope, run),
  };
}
