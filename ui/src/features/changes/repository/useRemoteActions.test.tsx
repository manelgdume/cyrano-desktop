import { within } from "@testing-library/react";
import { backend, sent } from "@/test/backend";
import { answer, choose, openChanges, pickIn, press, projectFolder } from "@/test/sourceControl";

const URL = "https://example.com/fork.git";

async function addFork(panel: HTMLElement) {
  await pickIn(panel, "Remote", "Add remote…");
  await answer("Add a remote", URL);
  await answer("Name of the remote", "fork");
}

test("a remote is added with the address and name typed", async () => {
  const panel = await openChanges();

  await addFork(panel);

  await within(panel).findByText("Remote fork added.");
  expect(sent("changeRemoteCommand")).toEqual([
    { ...projectFolder, action: { type: "add", name: "fork", url: URL } },
  ]);
});

test("a remote that can't be reached is added, and says so", async () => {
  const panel = await openChanges();
  backend.commands.changeRemoteCommand = async () => ({ remotes: [], fetchError: "not found" });

  await addFork(panel);

  expect(
    await within(panel).findByText("Remote added, but fetching from it failed: not found"),
  ).toBeInTheDocument();
});

test("removing a remote asks first", async () => {
  const panel = await openChanges();

  await pickIn(panel, "Remote", "Remove remote…");
  await choose("Remove remote", "origin");
  expect(sent("changeRemoteCommand")).toEqual([]);
  await press("Remove the remote origin?", "Remove remote");

  await within(panel).findByText("Remote origin removed.");
  expect(backend.remotes).toEqual([]);
});
