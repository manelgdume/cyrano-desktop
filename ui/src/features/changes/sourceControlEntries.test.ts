import type { PullRequest, RepoStatus } from "@/ipc/api";
import { fileChange, repoStatus } from "@/test/fakeBackend";
import { mainEntries, submenus, type MenuEntry, type RepositoryState } from "./sourceControlEntries";
import type { SourceControl } from "./useSourceControl";

const group = () => new Proxy({}, { get: () => () => {} });
const git = {
  message: "",
  repository: {
    branch: group(),
    operation: group(),
    remote: group(),
    stash: group(),
    tag: group(),
    worktree: group(),
  },
} as unknown as SourceControl;

/** A clean project folder on a branch that is on the remote, less what is said. */
const state = (status: Partial<RepoStatus> = {}, fields: Partial<RepositoryState> = {}): RepositoryState => ({
  status: repoStatus({ upstream: "origin/main", ...status }),
  hasStashes: false,
  pullRequest: null,
  canOpenPullRequest: false,
  canSwitch: true,
  ...fields,
});

const actions = (entries: MenuEntry[]) => entries.filter((entry) => entry !== "separator");
const inMenu = (menu: string, about: RepositoryState) =>
  actions(
    menu === "main"
      ? mainEntries(git, about)
      : submenus(git, about).find((sub) => sub.label === menu)!.entries,
  );
const off = (menu: string, about: RepositoryState) =>
  inMenu(menu, about)
    .filter((entry) => entry.off)
    .map((entry) => entry.label);

const untracked = fileChange("new.ts", { kind: "U" });
const staged = fileChange("a.ts", { staged: true });

test.each<[string, string, RepositoryState, string[]]>([
  ["an unpublished branch", "main", state({ upstream: null }), ["Pull"]],
  ["an unpublished branch", "Pull, push", state({ upstream: null }), ["Pull", "Pull (rebase)", "Force push"]],
  ["a branch an agent works on", "main", state({}, { canSwitch: false }), ["Checkout to…"]],
  ["nothing changed", "Changes", state(), ["Stage all", "Unstage all", "Discard all"]],
  ["all staged", "Changes", state({ changes: [staged] }), ["Stage all", "Discard all"]],
  ["none staged", "Changes", state({ changes: [untracked] }), ["Unstage all"]],
  ["a branch already published", "Branch", state(), ["Publish branch…"]],
  [
    "a detached HEAD",
    "Branch",
    state({ branch: null, upstream: null }),
    ["Rename branch…", "Publish branch…"],
  ],
])("with %s, %s has off what can't be done", (_what, menu, about, expected) => {
  expect(off(menu, about)).toEqual(expected);
});

test("only tracked files can be stashed without asking for the new ones too", () => {
  const about = state({ changes: [untracked] }, { hasStashes: true });

  expect(off("Stash", about)).toEqual(["Stash…", "Stash staged…"]);
});

test("an operation half way can be continued or aborted, and not mixed with others", () => {
  const halfway = state({ operation: "merge", changes: [staged] });

  const labels = inMenu("Commit", halfway).map((entry) => entry.label);

  expect(labels).toEqual(expect.arrayContaining(["Continue the operation", "Abort the operation"]));
  expect(off("Commit", halfway)).toEqual([
    "Undo last commit",
    "Commit (amend)",
    "Commit staged (amend)",
    "Commit all (amend)",
  ]);
  expect(off("Branch", halfway)).toEqual(expect.arrayContaining(["Merge…", "Rebase branch…"]));
});

test.each<[string, PullRequest | null, boolean, string | undefined]>([
  ["that has one opens it", { number: 7 } as PullRequest, true, "Open pull request #7"],
  ["without one creates it", null, true, "Create pull request"],
  ["of the project folder has none", null, false, undefined],
])("the pull request of a branch %s", (_what, pullRequest, canOpenPullRequest, expected) => {
  const entries = inMenu("Branch", state({}, { pullRequest, canOpenPullRequest }));

  expect(entries.find((entry) => entry.label.includes("pull request"))?.label).toBe(expected);
});

test("pull and push count their commits", () => {
  const counts = mainEntries(git, state({ ahead: 2, behind: 3 })).map(
    (entry) => entry !== "separator" && entry.count,
  );

  expect(counts).toEqual([3, 2, undefined, undefined, undefined]);
});
