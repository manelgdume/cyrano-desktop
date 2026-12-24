import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { useProject } from "@/app/queries/projects";
import { shortPath } from "@/features/agent/format";
import { useOpenProject } from "@/features/projects/useOpenProject";
import { commands, type Worktree } from "@/ipc/api";
import { separatorOf, toSlashes } from "@/lib/paths";
import { pickOne, promptText, type Choice } from "@/stores/ask";
import { confirm } from "@/stores/confirm";
import { useUi } from "@/stores/ui";
import { branchChoices } from "./pickers";
import { useGitCommand, type Run } from "./useGitCommand";

type WorktreeAction = Parameters<typeof commands.changeWorktreeCommand>[0]["action"];

/** Creating, opening and deleting the repository's worktrees. */
export function useWorktreeActions(scope: Scope, run: Run) {
  const git = useGitCommand(scope.projectId);
  const root = useProject(scope.projectId)?.rootPath;
  const project = useOpenProject();
  const isRoot = (worktree: Worktree) => root !== undefined && isSamePath(worktree.path, root);
  const changeWorktree = (action: WorktreeAction) =>
    git(commands.changeWorktreeCommand({ ...scope, action }));

  return {
    create: () =>
      run(async () => {
        const branch = await pickFreeBranch(scope);
        if (!branch) return;
        const path = await promptText({
          title: t("Folder of the worktree"),
          body: t("It is created with the files of {branch} in it.", { branch }),
          value: root ? suggestedFolder(root, branch) : "",
          action: t("Create worktree"),
        });
        if (!path) return;
        await changeWorktree({ type: "create", path, branch });
        return t("Worktree created in {path}", { path });
      }),
    /** An agent's opens its session; any other, as a project. */
    open: () =>
      run(async () => {
        const worktree = await pickWorktree(scope, t("Open worktree"), (candidate) =>
          isRoot(candidate)
            ? null
            : {
                value: candidate.path,
                label: worktreeLabel(candidate),
                hint: candidate.sessionId ? t("Agent") : undefined,
              },
        );
        if (!worktree) return;
        if (worktree.sessionId) return useUi.getState().openSession(worktree.sessionId);
        await project.open(worktree.path);
      }),
    delete: () =>
      run(async () => {
        const worktree = await pickWorktree(scope, t("Delete worktree"), (candidate) =>
          candidate.main || isRoot(candidate)
            ? null
            : {
                value: candidate.path,
                label: worktreeLabel(candidate),
                hint: candidate.sessionId ? t("An agent works in it") : undefined,
                disabled: !!candidate.sessionId,
              },
        );
        if (!worktree || !(await confirmDelete(worktree))) return;
        const { path } = worktree;
        const { kept } = await changeWorktree({ type: "delete", path, force: false });
        if (kept) {
          if (!(await confirmUncommitted())) return;
          await changeWorktree({ type: "delete", path, force: true });
        }
        return t("Worktree deleted.");
      }),
  };
}

const isSamePath = (one: string, other: string) =>
  toSlashes(one).toLowerCase() === toSlashes(other).toLowerCase();

const worktreeLabel = (worktree: Worktree) =>
  `${worktree.branch ?? t("No branch")} — ${shortPath(worktree.path).name}`;

/** Next to the project: `/code/api.worktrees/fix-login`. */
const suggestedFolder = (root: string, branch: string) =>
  `${root}.worktrees${separatorOf(root)}${branch.replaceAll("/", "-")}`;

/** A branch can only be checked out in one place at a time. */
async function pickFreeBranch(scope: Scope): Promise<string | undefined> {
  const { worktrees } = await commands.listWorktreesCommand(scope);
  const taken = new Set(worktrees.map((worktree) => worktree.branch));
  const picked = await pickOne({
    title: t("Branch for the worktree"),
    placeholder: t("Search or create a branch"),
    empty: t("Every branch is checked out already. Type a name to create one."),
    choices: branchChoices(scope, (branch) => !branch.remote && !taken.has(branch.name)),
    create: (name) => t("Create branch “{name}”", { name }),
  });
  return picked?.value;
}

/** Asks which worktree; those `toChoice` gives `null` for are left out. */
async function pickWorktree(
  scope: Scope,
  title: string,
  toChoice: (worktree: Worktree) => Choice | null,
): Promise<Worktree | undefined> {
  const { worktrees } = await commands.listWorktreesCommand(scope);
  const picked = await pickOne({
    title,
    placeholder: t("Search worktrees"),
    empty: t("There are no other worktrees."),
    choices: worktrees.flatMap((worktree) => toChoice(worktree) ?? []),
  });
  return worktrees.find((worktree) => worktree.path === picked?.value);
}

const confirmDelete = (worktree: Worktree) =>
  confirm({
    title: t("Delete this worktree?"),
    body: t("The folder {path} is deleted. Its branch and commits stay.", { path: worktree.path }),
    action: t("Delete worktree"),
  });

const confirmUncommitted = () =>
  confirm({
    title: t("Delete it with its changes?"),
    body: t("It has changes that are not committed. They are lost. This can't be undone."),
    action: t("Delete worktree"),
  });
