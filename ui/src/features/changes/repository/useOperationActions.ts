import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands } from "@/ipc/api";
import { confirm } from "@/stores/confirm";
import { useGitCommand, type Run } from "./useGitCommand";

/** Going on with a merge, rebase, cherry-pick or revert that stopped half way, or undoing it. */
export function useOperationActions(scope: Scope, run: Run) {
  const git = useGitCommand(scope.projectId);
  return {
    continue: () =>
      run(async () => {
        const { status } = await git(commands.resolveOperationCommand({ ...scope, action: "continue" }));
        return status.operation ? undefined : t("Finished.");
      }),
    abort: () =>
      run(async () => {
        const sure = await confirm({
          title: t("Abort it?"),
          body: t("Everything goes back to how it was before, and the conflicts you resolved are lost."),
          action: t("Abort"),
        });
        if (!sure) return;
        await git(commands.resolveOperationCommand({ ...scope, action: "abort" }));
        return t("Aborted.");
      }),
  };
}
