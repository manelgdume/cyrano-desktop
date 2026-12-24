import { within } from "@testing-library/react";
import { backend, sent } from "@/test/backend";
import { answer, choose, openChanges, pickIn, projectFolder } from "@/test/sourceControl";

test("a branch is published to the only remote there is", async () => {
  const panel = await openChanges({ upstream: null });

  await pickIn(panel, "Branch", "Publish branch…");

  await within(panel).findByText("Pushed to origin.");
  expect(sent("syncBranchCommand")).toEqual([
    { ...projectFolder, action: { type: "push_to", remote: "origin" } },
  ]);
});

test("with several remotes, publishing asks which", async () => {
  const panel = await openChanges({ upstream: null });
  backend.remotes.push({ name: "fork", url: "https://example.com/fork.git" });

  await pickIn(panel, "Branch", "Publish branch…");
  await choose("Publish the branch to", "fork");

  expect(await within(panel).findByText("Pushed to fork.")).toBeInTheDocument();
});

test("without remotes, publishing adds one", async () => {
  const panel = await openChanges({ upstream: null });
  backend.remotes = [];

  await pickIn(panel, "Branch", "Publish branch…");
  await answer("Add a remote", "https://example.com/api.git");
  await answer("Name of the remote", "origin");

  await within(panel).findByText("Pushed to origin.");
  expect(backend.remotes).toEqual([{ name: "origin", url: "https://example.com/api.git" }]);
});
