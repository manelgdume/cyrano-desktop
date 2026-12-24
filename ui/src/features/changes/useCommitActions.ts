import { useState } from "react";
import { t } from "@/app/i18n";
import type { RepoStatus } from "@/ipc/api";
import { confirm } from "@/stores/confirm";
import { defaultMessage } from "./commitMessage";
import type { Run } from "./repository/useGitCommand";
import type { GitActions } from "./useGit";

interface CommitOptions {
  /** Every change, not only what is staged. */
  all?: boolean;
  signoff?: boolean;
  then?: "push" | "sync";
}

/** The commit message being written, and committing with it, amending and undoing. */
export function useCommitActions(git: GitActions, status: RepoStatus | null | undefined, run: Run) {
  const [message, setMessage] = useState("");
  const changes = status?.changes ?? [];
  /** The last commit is on the remote too: rewriting it there takes a force push. */
  const pushed = !!status?.upstream && status.ahead === 0;

  const commit = ({ all = false, signoff = false, then }: CommitOptions = {}) =>
    run(async () => {
      const { pushError } = await git.commit.mutateAsync({
        message: message.trim() || defaultMessage(changes, { all }),
        all,
        amend: false,
        signoff,
        push: then === "push",
      });
      setMessage("");
      if (then === "sync") {
        await git.sync.mutateAsync({ type: "sync" });
        return t("Committed and synced.");
      }
      // The commit is made even when the push fails: say both.
      if (pushError) return t("Committed, but the push failed: {error}", { error: pushError });
      return then === "push" ? t("Committed and pushed.") : t("Committed.");
    });

  const amend = ({ all = false }: Pick<CommitOptions, "all"> = {}) =>
    run(async () => {
      if (!message.trim() && !changes.some((change) => change.staged || all))
        return t("Stage the changes to add to the last commit, or write its new message.");
      if (pushed && !(await confirmAmend())) return;
      await git.commit.mutateAsync({
        message: message.trim(),
        all,
        amend: true,
        signoff: false,
        push: false,
      });
      setMessage("");
      return t("Last commit amended.");
    });

  const undo = () =>
    run(async () => {
      if (pushed && !(await confirmUndo())) return;
      const undone = await git.undo.mutateAsync();
      setMessage((current) => (current.trim() ? current : undone.message));
      return t("Last commit undone. Its changes are staged.");
    });

  return { message, setMessage, commit, amend, undo };
}

const confirmAmend = () =>
  confirm({
    title: t("Amend a pushed commit?"),
    body: t(
      "The last commit is already on the remote. Amending rewrites it, so you will need a force push afterwards.",
    ),
    action: t("Amend"),
  });

const confirmUndo = () =>
  confirm({
    title: t("Undo a pushed commit?"),
    body: t(
      "The last commit is already on the remote and stays there. Here it is taken back, with its changes staged.",
    ),
    action: t("Undo commit"),
  });
