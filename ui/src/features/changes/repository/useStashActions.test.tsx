import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { choose, openChanges, pickIn, press, projectFolder } from "@/test/sourceControl";

const STASH = "On main: half done";

async function openStashed() {
  const panel = await openChanges();
  backend.stashes.push({ id: "older", message: "On main: older", time: "2026-01-01T00:00:00Z" });
  backend.stashes.unshift({ id: "latest", message: STASH, time: "2026-01-02T00:00:00Z" });
  return panel;
}

test("changes are stashed with the commit message being written as their name", async () => {
  const panel = await openChanges();
  await userEvent.type(within(panel).getByLabelText("Commit message"), "half done");

  await pickIn(panel, "Stash", "Stash (include untracked)…");
  await press("Stash changes", "Stash");

  await within(panel).findByText("Changes stashed.");
  expect(sent("changeStashCommand")).toEqual([
    { ...projectFolder, action: { type: "save", message: "half done", scope: "all" } },
  ]);
});

test("a stash can be looked at", async () => {
  const panel = await openStashed();

  await pickIn(panel, "Stash", "View stash…");
  await choose("View stash", STASH);

  expect(await screen.findByText(/stashed line/)).toBeInTheDocument();
  await press(STASH, "Close");
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
});

test("a stash is brought back by picking it", async () => {
  const panel = await openStashed();

  await pickIn(panel, "Stash", "Pop stash…");
  await choose("Pop stash", STASH);

  await within(panel).findByText("Stash restored.");
  expect(backend.stashes.map((stash) => stash.id)).toEqual(["older"]);
});

test("the latest stash is applied without asking, and stays saved", async () => {
  const panel = await openStashed();

  await pickIn(panel, "Stash", "Apply latest stash");

  await within(panel).findByText("Stash applied. It is still saved.");
  expect(sent("changeStashCommand")).toEqual([{ ...projectFolder, action: { type: "apply", id: "latest" } }]);
});

test("deleting every stash asks first", async () => {
  const panel = await openStashed();

  await pickIn(panel, "Stash", "Drop all stashes…");
  await screen.findByRole("dialog", { name: "Delete every stash?" });
  expect(backend.stashes).toHaveLength(2);
  await press("Delete every stash?", "Delete all");

  await within(panel).findByText("Stashes deleted.");
  expect(backend.stashes).toHaveLength(0);
});
