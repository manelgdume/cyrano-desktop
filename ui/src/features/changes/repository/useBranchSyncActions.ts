import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands, type SyncAction } from "@/ipc/api";
import { addRemote } from "./addRemote";
import { pickBranch, pickRemote, remoteChoices } from "./pickers";
import { useGitCommand, type Run } from "./useGitCommand";

/** Bringing and sending the branch from and to a place other than its upstream. */
export function useBranchSyncActions(scope: Scope, run: Run) {
  const git = useGitCommand(scope.projectId);
  const sync = (action: SyncAction) => git(commands.syncBranchCommand({ ...scope, action }));

  const pushTo = async (remote: string | undefined) => {
    if (!remote) return;
    await sync({ type: "push_to", remote });
    return t("Pushed to {remote}.", { remote });
  };

  /** The only remote there is, the one picked among several, or a new one when there are none. */
  const publishTarget = async () => {
    const remotes = await remoteChoices(scope);
    if (remotes.length === 0) return (await addRemote(scope, git))?.name;
    if (remotes.length === 1) return remotes[0]!.value;
    return pickRemote(scope, t("Publish the branch to"));
  };

  return {
    publish: () => run(async () => pushTo(await publishTarget())),
    pullFrom: () =>
      run(async () => {
        const branch = await pickBranch(scope, t("Pull from"), (candidate) => candidate.remote);
        if (!branch) return;
        await sync({ type: "pull_from", branch });
        return t("Pulled from {branch}.", { branch });
      }),
    pushTo: () => run(async () => pushTo(await pickRemote(scope, t("Push to")))),
  };
}
