import { openUrl } from "@tauri-apps/plugin-opener";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import type { PullRequest, RepoStatus, Session, StageAction, SyncAction } from "@/ipc/api";
import { shortPath } from "@/features/agent/format";
import { confirm } from "@/stores/confirm";
import { useRepositoryActions } from "./repository/useRepositoryActions";
import { useActionReport } from "./useActionReport";
import { useCloneRepository } from "./useCloneRepository";
import { useCommitActions } from "./useCommitActions";
import { useGitActions } from "./useGit";

export type SourceControl = ReturnType<typeof useSourceControl>;

/** Those that need nothing but the branch and its upstream. */
type RemoteAction = Exclude<SyncAction["type"], "pull_from" | "push_to">;

/** What the Changes tab does to the repository, with the commit message being written and what
 *  the last action said. Anything that can lose work asks first. */
export function useSourceControl(scope: Scope, status: RepoStatus | null | undefined, session?: Session) {
  const git = useGitActions(scope);
  const { notice, setNotice, error, busy, report, run } = useActionReport();
  const commitActions = useCommitActions(git, status, run);
  const cloneRepository = useCloneRepository();
  const repository = useRepositoryActions(scope, status?.branch ?? null, run);

  const change = (action: StageAction, paths: string[] = []) =>
    report(async () => void (await git.change.mutateAsync({ action, paths })));

  /** Discards what is not staged of `paths`, all from the same `folder` when there is one, or
   *  of every file. */
  const discard = (paths: string[] = [], folder?: string) =>
    report(async () => {
      if (await confirmDiscard(paths, folder)) await git.change.mutateAsync({ action: "discard", paths });
    });

  const remote = (type: RemoteAction) =>
    run(async () => {
      if (type === "force_push" && !(await confirmForcePush(status?.branch ?? ""))) return;
      return describeSync(type, await git.sync.mutateAsync({ type }));
    });

  const switchBranch = (branch: string, { create = false } = {}) =>
    run(async () => {
      const after = await git.branch.mutateAsync({ branch, create });
      return t("On branch {branch}.", { branch: after.branch ?? branch });
    });

  const clone = () => run(() => cloneRepository((url) => setNotice(t("Cloning {url}…", { url }))));

  const openPr = (pullRequest: PullRequest | null | undefined) =>
    run(async () => {
      if (pullRequest) return void openUrl(pullRequest.url);
      const created = await git.pr.mutateAsync({
        title: session?.title ?? status?.branch ?? "Changes",
        body: "",
      });
      void openUrl(created.url);
      return t("Pull request created.");
    });

  return {
    ...commitActions,
    notice,
    error,
    busy,
    syncing: git.sync.isPending,
    change,
    remote,
    switchBranch,
    discard,
    openPr,
    clone,
    repository,
  };
}

/** What is said once `type` is done, with the repository as it was left. */
function describeSync(type: RemoteAction, after: RepoStatus): string {
  if (type.startsWith("fetch"))
    return after.behind > 0
      ? t("Commits to pull: {count}.", { count: after.behind })
      : t("Nothing new on the remote.");
  if (type.startsWith("pull")) return t("Pulled.");
  return type === "sync" ? t("Branch is in sync.") : t("Pushed.");
}

const confirmForcePush = (branch: string) =>
  confirm({
    title: t("Force push {branch}?", { branch }),
    body: t(
      "The remote branch is replaced with yours. Git refuses if it has commits you have not brought in yet.",
    ),
    action: t("Force push"),
  });

function confirmDiscard(paths: string[], folder?: string): Promise<boolean> {
  const name = folder ?? (paths[0] ? shortPath(paths[0]).name : null);
  return confirm({
    title: name ? t("Discard changes in {path}?", { path: name }) : t("Discard every change?"),
    body: discardWarning(paths, folder),
    action: t("Discard"),
  });
}

function discardWarning(paths: string[], folder?: string): string {
  if (folder)
    return t(
      "The unstaged changes of {count} files are lost, and new files are deleted. This can't be undone.",
      { count: paths.length },
    );
  if (paths[0]) return t("Its unstaged changes are lost, and a new file is deleted. This can't be undone.");
  return t(
    "All unstaged changes are lost, and new files are deleted. This can't be undone. Stash them to keep them for later.",
  );
}
