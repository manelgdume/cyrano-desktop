import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands, type Branch } from "@/ipc/api";
import { pickOne } from "@/stores/ask";
import { confirm } from "@/stores/confirm";
import { askBranchName, branchChoices, pickBranch, tagChoices } from "./pickers";
import { useGitCommand, type Run } from "./useGitCommand";

type BranchAction = Parameters<typeof commands.changeBranchCommand>[0]["action"];

/** Moving between branches, and creating, joining, renaming and deleting them. `current` is the
 *  one checked out; `null` on a detached HEAD. */
export function useBranchActions(scope: Scope, current: string | null, run: Run) {
  const git = useGitCommand(scope.projectId);
  const isOther = (branch: Branch) => branch.name !== current;
  const changeBranch = (action: BranchAction) => git(commands.changeBranchCommand({ ...scope, action }));

  /** With `create`, a new branch from `start`, or from where the folder is. */
  const switchTo = async (
    branch: string,
    { create = false, start = null }: { create?: boolean; start?: string | null } = {},
  ) => {
    const { status } = await git(
      commands.switchBranchCommand({ projectId: scope.projectId, branch, create, start }),
    );
    return t("On branch {branch}.", { branch: status.branch ?? branch });
  };

  return {
    checkout: () =>
      run(async () => {
        const picked = await pickOne({
          title: t("Checkout to"),
          placeholder: t("Search or create a branch"),
          empty: t("There are no other branches."),
          choices: branchChoices(scope, isOther),
          create: (name) => t("Create branch “{name}”", { name }),
        });
        if (picked) return switchTo(picked.value, { create: picked.created });
      }),
    create: () =>
      run(async () => {
        const name = await askBranchName(t("Create branch"));
        if (name) return switchTo(name, { create: true });
      }),
    createFrom: () =>
      run(async () => {
        const start = await pickOne({
          title: t("Create the branch from"),
          placeholder: t("Search branches and tags"),
          empty: t("There are no branches yet."),
          choices: startingPoints(scope),
        });
        const name = start && (await askBranchName(t("Create branch")));
        if (name) return switchTo(name, { create: true, start: start.value });
      }),
    merge: () =>
      run(async () => {
        const title = t("Merge into {branch}", { branch: current ?? "HEAD" });
        const branch = await pickBranch(scope, title, isOther);
        if (!branch) return;
        await changeBranch({ type: "merge", branch });
        return t("{branch} is merged.", { branch });
      }),
    rebase: () =>
      run(async () => {
        const title = t("Rebase {branch} onto", { branch: current ?? "HEAD" });
        const onto = await pickBranch(scope, title, isOther);
        if (!onto) return;
        await changeBranch({ type: "rebase", onto });
        return t("Rebased onto {branch}.", { branch: onto });
      }),
    rename: () =>
      run(async () => {
        const name = await askBranchName(t("Rename branch"), current ?? "");
        if (!name || name === current) return;
        await changeBranch({ type: "rename", name });
        return t("The branch is now {branch}.", { branch: name });
      }),
    delete: () =>
      run(async () => {
        const branch = await pickBranch(
          scope,
          t("Delete branch"),
          (candidate) => !candidate.remote && isOther(candidate),
        );
        if (!branch) return;
        const { kept } = await changeBranch({ type: "delete", branch, force: false });
        if (kept) {
          if (!(await confirmUnmerged(branch))) return;
          await changeBranch({ type: "delete", branch, force: true });
        }
        return t("Branch {branch} deleted.", { branch });
      }),
    deleteRemote: () =>
      run(async () => {
        const branch = await pickBranch(scope, t("Delete remote branch"), (candidate) => candidate.remote);
        if (!branch || !(await confirmRemote(branch))) return;
        await changeBranch({ type: "delete_remote", branch });
        return t("Branch {branch} deleted.", { branch });
      }),
  };
}

/** The branches, and the tags that aren't called like one of them. */
async function startingPoints(scope: Scope) {
  const [branches, tags] = await Promise.all([branchChoices(scope, () => true), tagChoices(scope)]);
  const taken = new Set(branches.map((branch) => branch.value));
  const others = tags.filter((tag) => !taken.has(tag.value));
  return [...branches, ...others.map((tag) => ({ ...tag, hint: t("tag") }))];
}

const confirmUnmerged = (branch: string) =>
  confirm({
    title: t("Delete {branch} anyway?", { branch }),
    body: t("It has commits that are not merged. They are lost with it."),
    action: t("Delete branch"),
  });

const confirmRemote = (branch: string) =>
  confirm({
    title: t("Delete {branch} from the remote?", { branch }),
    body: t("It is deleted for everyone who uses that repository. Your local branches stay."),
    action: t("Delete branch"),
  });
