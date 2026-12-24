import { screen, waitFor, within } from "@testing-library/react";
import { useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { choose, openChanges, pickIn, press, projectFolder } from "@/test/sourceControl";

/** The changes of a project with three worktrees more: an agent's, and two of its user. */
async function openWorktrees() {
  const panel = await openChanges();
  backend.worktrees = [
    { path: "/code/api", branch: "main", main: true, sessionId: null },
    { path: "/wt/s9", branch: "agent/s9", main: false, sessionId: "s9" },
    { path: "/wt/clean", branch: "clean", main: false, sessionId: null },
    { path: "/wt/dirty", branch: "dirty", main: false, sessionId: null },
  ];
  return panel;
}

test("a worktree gets a folder next to the project", async () => {
  const panel = await openWorktrees();

  await pickIn(panel, "Worktrees", "Create worktree…");
  await choose("Branch for the worktree", "develop");
  await press("Folder of the worktree", "Create worktree");

  const path = "/code/api.worktrees/develop";
  await within(panel).findByText(`Worktree created in ${path}`);
  expect(sent("changeWorktreeCommand")).toEqual([
    { ...projectFolder, action: { type: "create", path, branch: "develop" } },
  ]);
});

test("neither the project folder nor an agent's worktree can be deleted", async () => {
  const panel = await openWorktrees();

  await pickIn(panel, "Worktrees", "Delete worktree…");

  const dialog = await screen.findByRole("dialog", { name: "Delete worktree" });
  expect(await within(dialog).findByRole("option", { name: /agent\/s9/ })).toBeDisabled();
  expect(within(dialog).queryByRole("option", { name: /^main/ })).not.toBeInTheDocument();
});

test("a worktree is deleted once confirmed", async () => {
  const panel = await openWorktrees();

  await pickIn(panel, "Worktrees", "Delete worktree…");
  await choose("Delete worktree", "clean");
  await press("Delete this worktree?", "Delete worktree");

  await within(panel).findByText("Worktree deleted.");
  expect(sent("changeWorktreeCommand")).toEqual([
    { ...projectFolder, action: { type: "delete", path: "/wt/clean", force: false } },
  ]);
});

test("a worktree with changes is deleted only when sure of losing them", async () => {
  const panel = await openWorktrees();

  await pickIn(panel, "Worktrees", "Delete worktree…");
  await choose("Delete worktree", "dirty");
  await press("Delete this worktree?", "Delete worktree");
  await press("Delete it with its changes?", "Delete worktree");

  await within(panel).findByText("Worktree deleted.");
  expect(sent("changeWorktreeCommand").map((change) => change.action)).toEqual([
    { type: "delete", path: "/wt/dirty", force: false },
    { type: "delete", path: "/wt/dirty", force: true },
  ]);
});

test("opening an agent's worktree opens its session", async () => {
  const panel = await openWorktrees();

  await pickIn(panel, "Worktrees", "Open worktree…");
  await choose("Open worktree", "agent/s9");

  await waitFor(() => expect(useUi.getState().activeId).toBe("s9"));
});
