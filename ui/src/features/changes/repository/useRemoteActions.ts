import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands } from "@/ipc/api";
import { confirm } from "@/stores/confirm";
import { addRemote } from "./addRemote";
import { pickRemote } from "./pickers";
import { useGitCommand, type Run } from "./useGitCommand";

/** Adding and removing remotes. */
export function useRemoteActions(scope: Scope, run: Run) {
  const git = useGitCommand(scope.projectId);
  return {
    add: () =>
      run(async () => {
        const added = await addRemote(scope, git);
        if (!added) return;
        return added.fetchError
          ? t("Remote added, but fetching from it failed: {error}", { error: added.fetchError })
          : t("Remote {remote} added.", { remote: added.name });
      }),
    remove: () =>
      run(async () => {
        const name = await pickRemote(scope, t("Remove remote"));
        if (!name || !(await confirmRemove(name))) return;
        await git(commands.changeRemoteCommand({ ...scope, action: { type: "remove", name } }));
        return t("Remote {remote} removed.", { remote: name });
      }),
  };
}

const confirmRemove = (remote: string) =>
  confirm({
    title: t("Remove the remote {remote}?", { remote }),
    body: t(
      "Only this computer forgets it, with the copies of its branches. The repository there stays as it is.",
    ),
    action: t("Remove remote"),
  });
