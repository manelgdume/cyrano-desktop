import { screen, waitFor, within } from "@testing-library/react";
import { backend, sent } from "@/test/backend";
import { answer, choose, openChanges, pickIn, press, projectFolder } from "@/test/sourceControl";

test("a branch is merged by picking it", async () => {
  const panel = await openChanges();

  await pickIn(panel, "Branch", "Merge…");
  await choose("Merge into main", "develop");

  await within(panel).findByText("develop is merged.");
  expect(sent("changeBranchCommand")).toEqual([
    { ...projectFolder, action: { type: "merge", branch: "develop" } },
  ]);
});

test("a branch with commits of its own is deleted only when sure", async () => {
  const panel = await openChanges();
  backend.branches.push({ name: "unmerged", current: false, remote: false });

  await pickIn(panel, "Branch", "Delete branch…");
  await choose("Delete branch", "unmerged");
  await press("Delete unmerged anyway?", "Delete branch");

  await within(panel).findByText("Branch unmerged deleted.");
  expect(sent("changeBranchCommand").map((change) => change.action)).toEqual([
    { type: "delete", branch: "unmerged", force: false },
    { type: "delete", branch: "unmerged", force: true },
  ]);
});

test("only the branches of the remote can be deleted there, and it asks", async () => {
  const panel = await openChanges();
  backend.branches.push({ name: "origin/old", current: false, remote: true });

  await pickIn(panel, "Branch", "Delete remote branch…");
  const dialog = await screen.findByRole("dialog", { name: "Delete remote branch" });
  await within(dialog).findByRole("option", { name: /^origin\/old/ });
  expect(within(dialog).getAllByRole("option")).toHaveLength(1);
  await choose("Delete remote branch", "origin/old");
  await press("Delete origin/old from the remote?", "Delete branch");

  await within(panel).findByText("Branch origin/old deleted.");
  expect(sent("changeBranchCommand")).toEqual([
    { ...projectFolder, action: { type: "delete_remote", branch: "origin/old" } },
  ]);
});

test("a branch can start from a tag", async () => {
  const panel = await openChanges();
  backend.tags.push({ name: "v1.0", summary: "first" });

  await pickIn(panel, "Branch", "Create branch from…");
  await choose("Create the branch from", "v1.0");
  await answer("Create branch", "hotfix");

  await waitFor(() =>
    expect(sent("switchBranchCommand")).toEqual([
      { projectId: "p1", branch: "hotfix", create: true, start: "v1.0" },
    ]),
  );
});

test("a branch renamed to what it is called stays as it is", async () => {
  const panel = await openChanges();

  await pickIn(panel, "Branch", "Rename branch…");
  await answer("Rename branch", "main");
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent("changeBranchCommand")).toEqual([]);

  await pickIn(panel, "Branch", "Rename branch…");
  await answer("Rename branch", "trunk");
  expect(await within(panel).findByText("The branch is now trunk.")).toBeInTheDocument();
});
