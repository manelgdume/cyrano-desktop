// What the "…" menu of the Changes tab offers, submenu by submenu.
import { t } from "@/app/i18n";
import type { PullRequest, RepoStatus } from "@/ipc/api";
import type { SourceControl } from "./useSourceControl";

export interface MenuAction {
  label: string;
  run: () => unknown;
  /** It can't be done now. */
  off?: boolean;
  /** A number shown at its end; not a zero. */
  count?: number;
}

export type MenuEntry = MenuAction | "separator";

/** What the repository is like, which decides what can be done. */
export interface RepositoryState {
  status: RepoStatus | null | undefined;
  hasStashes: boolean;
  pullRequest: PullRequest | null | undefined;
  /** The session works on a branch of its own, which a pull request can be made from. */
  canOpenPullRequest: boolean;
  /** This is the project folder, and no agent is working in it: its branch can change. */
  canSwitch: boolean;
}

export function mainEntries(git: SourceControl, { status, canSwitch }: RepositoryState): MenuEntry[] {
  return [
    { label: t("Pull"), run: () => git.remote("pull"), off: !status?.upstream, count: status?.behind },
    { label: t("Push"), run: () => git.remote("push"), count: status?.ahead },
    { label: t("Clone…"), run: git.clone },
    { label: t("Checkout to…"), run: git.repository.branch.checkout, off: !canSwitch },
    { label: t("Fetch"), run: () => git.remote("fetch") },
  ];
}

/** The submenus, in order. */
export function submenus(git: SourceControl, state: RepositoryState) {
  return [
    { label: t("Commit"), entries: commitEntries(git, state) },
    { label: t("Changes"), entries: changeEntries(git, state) },
    { label: t("Pull, push"), entries: syncEntries(git, state) },
    { label: t("Branch"), entries: branchEntries(git, state) },
    { label: t("Remote"), entries: remoteEntries(git) },
    { label: t("Stash"), entries: stashEntries(git, state) },
    { label: t("Tags"), entries: tagEntries(git) },
    { label: t("Worktrees"), entries: worktreeEntries(git) },
  ];
}

const hasChanges = ({ status }: RepositoryState) => !!status?.changes.length;
const hasStaged = ({ status }: RepositoryState) => !!status?.changes.some((change) => change.staged);
const hasUnstaged = ({ status }: RepositoryState) => !!status?.changes.some((change) => !change.staged);
const hasTracked = ({ status }: RepositoryState) => !!status?.changes.some((change) => change.kind !== "U");

function commitEntries(git: SourceControl, state: RepositoryState): MenuEntry[] {
  const { operation } = git.repository;
  const halfway = !!state.status?.operation;
  const clean = !hasChanges(state);
  const noneStaged = !hasStaged(state);
  const operationEntries: MenuEntry[] = [
    { label: t("Continue the operation"), run: operation.continue },
    { label: t("Abort the operation"), run: operation.abort },
  ];
  return [
    { label: t("Commit"), run: () => git.commit(), off: clean },
    { label: t("Commit staged"), run: () => git.commit(), off: noneStaged },
    { label: t("Commit all"), run: () => git.commit({ all: true }), off: clean },
    { label: t("Undo last commit"), run: git.undo, off: halfway },
    ...(halfway ? operationEntries : []),
    "separator",
    { label: t("Commit (amend)"), run: () => git.amend(), off: halfway },
    { label: t("Commit staged (amend)"), run: () => git.amend(), off: halfway || noneStaged },
    { label: t("Commit all (amend)"), run: () => git.amend({ all: true }), off: halfway || clean },
    "separator",
    { label: t("Commit (signed off)"), run: () => git.commit({ signoff: true }), off: clean },
    { label: t("Commit staged (signed off)"), run: () => git.commit({ signoff: true }), off: noneStaged },
    { label: t("Commit all (signed off)"), run: () => git.commit({ all: true, signoff: true }), off: clean },
  ];
}

function changeEntries(git: SourceControl, state: RepositoryState): MenuEntry[] {
  return [
    { label: t("Stage all"), run: () => git.change("stage"), off: !hasUnstaged(state) },
    { label: t("Unstage all"), run: () => git.change("unstage"), off: !hasStaged(state) },
    { label: t("Discard all"), run: () => git.discard(), off: !hasUnstaged(state) },
  ];
}

function syncEntries(git: SourceControl, { status }: RepositoryState): MenuEntry[] {
  const { branch } = git.repository;
  const unpublished = !status?.upstream;
  return [
    { label: t("Sync"), run: () => git.remote("sync") },
    "separator",
    { label: t("Pull"), run: () => git.remote("pull"), off: unpublished },
    { label: t("Pull (rebase)"), run: () => git.remote("pull_rebase"), off: unpublished },
    { label: t("Pull from…"), run: branch.pullFrom },
    "separator",
    { label: t("Push"), run: () => git.remote("push") },
    { label: t("Push to…"), run: branch.pushTo },
    { label: t("Force push"), run: () => git.remote("force_push"), off: unpublished },
    "separator",
    { label: t("Fetch"), run: () => git.remote("fetch") },
    { label: t("Fetch (prune)"), run: () => git.remote("fetch_prune") },
    { label: t("Fetch from all remotes"), run: () => git.remote("fetch_all") },
  ];
}

function branchEntries(git: SourceControl, state: RepositoryState): MenuEntry[] {
  const { status, pullRequest, canOpenPullRequest, canSwitch } = state;
  const { branch } = git.repository;
  const halfway = !!status?.operation;
  const detached = !status?.branch;
  const openPullRequest: MenuEntry = {
    label: pullRequest
      ? t("Open pull request #{number}", { number: pullRequest.number })
      : t("Create pull request"),
    run: () => git.openPr(pullRequest),
  };
  return [
    { label: t("Merge…"), run: branch.merge, off: halfway },
    { label: t("Rebase branch…"), run: branch.rebase, off: halfway },
    "separator",
    { label: t("Create branch…"), run: branch.create, off: !canSwitch },
    { label: t("Create branch from…"), run: branch.createFrom, off: !canSwitch },
    "separator",
    { label: t("Rename branch…"), run: branch.rename, off: !canSwitch || detached },
    { label: t("Delete branch…"), run: branch.delete },
    { label: t("Delete remote branch…"), run: branch.deleteRemote },
    "separator",
    { label: t("Publish branch…"), run: branch.publish, off: !!status?.upstream || detached },
    ...(canOpenPullRequest ? [openPullRequest] : []),
  ];
}

function remoteEntries({ repository: { remote } }: SourceControl): MenuEntry[] {
  return [
    { label: t("Add remote…"), run: remote.add },
    { label: t("Remove remote…"), run: remote.remove },
  ];
}

function stashEntries(git: SourceControl, state: RepositoryState): MenuEntry[] {
  const { stash } = git.repository;
  const none = !state.hasStashes;
  const suggested = git.message.trim();
  return [
    { label: t("Stash…"), run: () => stash.save("tracked", suggested), off: !hasTracked(state) },
    {
      label: t("Stash (include untracked)…"),
      run: () => stash.save("all", suggested),
      off: !hasChanges(state),
    },
    { label: t("Stash staged…"), run: () => stash.save("staged", suggested), off: !hasStaged(state) },
    "separator",
    { label: t("Apply latest stash"), run: stash.applyLatest, off: none },
    { label: t("Apply stash…"), run: stash.apply, off: none },
    "separator",
    { label: t("Pop latest stash"), run: stash.popLatest, off: none },
    { label: t("Pop stash…"), run: stash.pop, off: none },
    "separator",
    { label: t("Drop stash…"), run: stash.drop, off: none },
    { label: t("Drop all stashes…"), run: stash.clear, off: none },
    "separator",
    { label: t("View stash…"), run: stash.view, off: none },
  ];
}

function tagEntries({ repository: { tag } }: SourceControl): MenuEntry[] {
  return [
    { label: t("Create tag…"), run: tag.create },
    { label: t("Delete tag…"), run: tag.delete },
    { label: t("Delete remote tag…"), run: tag.deleteRemote },
    "separator",
    { label: t("Push tags"), run: tag.push },
  ];
}

function worktreeEntries({ repository: { worktree } }: SourceControl): MenuEntry[] {
  return [
    { label: t("Create worktree…"), run: worktree.create },
    { label: t("Open worktree…"), run: worktree.open },
    "separator",
    { label: t("Delete worktree…"), run: worktree.delete },
  ];
}
