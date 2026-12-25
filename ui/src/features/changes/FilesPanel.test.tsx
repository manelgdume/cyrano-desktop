import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { fileChange, repoStatus, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

/** The Files tab of a session whose worktree is on `agent/login`; the project is on `main`. */
async function openFiles() {
  useUi.setState({ panelTabs: ["files"], panelTab: "files" });
  renderShell(
    {
      sessions: [session({ id: "s1", branch: "agent/login" })],
      status: repoStatus({ branch: "agent/login", changes: [fileChange("login.ts")] }),
      branches: [
        { name: "main", current: true, remote: false },
        { name: "agent/login", current: false, remote: false },
      ],
    },
    "s1",
  );
  backend.commands.listFilesCommand = async () => ({ files: ["login.ts"] });
  backend.commands.listBranchFilesCommand = async () => ({ files: ["login.ts", "old.ts"] });
  const panel = await screen.findByRole("region", { name: "Files" });
  await within(panel).findByRole("treeitem", { name: /login\.ts/ });
  return panel;
}

async function pickBranch(panel: HTMLElement, from: string, to: string) {
  await userEvent.click(await within(panel).findByRole("button", { name: `Branch: ${from}` }));
  await userEvent.click(await screen.findByRole("menuitem", { name: new RegExp(`^${to}`) }));
}

const scope = { projectId: "p1", sessionId: "s1" };

test("the files are the ones of the worktree at first, with their changes", async () => {
  const panel = await openFiles();

  expect(await within(panel).findByRole("button", { name: "Branch: agent/login" })).toBeInTheDocument();
  expect(await within(panel).findByRole("treeitem", { name: "login.ts M" })).toBeInTheDocument();
  expect(sent("listBranchFilesCommand")).toEqual([]);
});

test("another branch shows its files, to read them only", async () => {
  const panel = await openFiles();
  backend.commands.getBranchFileCommand = async () => ({ text: "// old", binary: false });

  await pickBranch(panel, "agent/login", "main");
  await userEvent.click(await within(panel).findByRole("treeitem", { name: "old.ts" }));

  const text = await screen.findByRole("textbox", { name: "Contents of old.ts" });
  expect(text).toHaveValue("// old");
  expect(text).toHaveAttribute("readonly");
  expect(screen.getByText("Read only")).toBeInTheDocument();
  expect(within(panel).getByRole("treeitem", { name: "login.ts" })).toBeInTheDocument();
  expect(sent("listBranchFilesCommand")).toEqual([{ ...scope, branch: "main" }]);
  expect(sent("getBranchFileCommand")).toEqual([{ ...scope, branch: "main", path: "old.ts" }]);
  expect(sent("switchBranchCommand")).toEqual([]);
});

test("picking the branch of the worktree again goes back to its files", async () => {
  const panel = await openFiles();
  await pickBranch(panel, "agent/login", "main");
  await within(panel).findByRole("treeitem", { name: "old.ts" });

  await pickBranch(panel, "main", "agent/login");

  expect(await within(panel).findByRole("treeitem", { name: "login.ts M" })).toBeInTheDocument();
  expect(within(panel).queryByRole("treeitem", { name: "old.ts" })).not.toBeInTheDocument();
});

test("a branch that can not be read says why", async () => {
  const panel = await openFiles();
  backend.commands.listBranchFilesCommand = async () => {
    throw { kind: "unavailable", message: "there is no branch `main`" };
  };

  await pickBranch(panel, "agent/login", "main");

  expect(await within(panel).findByText(/there is no branch `main`/)).toBeInTheDocument();
});

test("outside a repository there is no branch to pick", async () => {
  useUi.setState({ panelTabs: ["files"], panelTab: "files" });
  renderShell({ sessions: [session({ id: "s1" })], status: null }, "s1");
  backend.commands.listFilesCommand = async () => ({ files: ["a.txt"] });

  const panel = await screen.findByRole("region", { name: "Files" });

  expect(await within(panel).findByRole("treeitem", { name: "a.txt" })).toBeInTheDocument();
  expect(within(panel).queryByRole("button", { name: /^Branch/ })).not.toBeInTheDocument();
});

test.each([
  ["a binary file", { text: null, binary: true }, "Binary file: no preview."],
  ["a file the branch does not have", { text: null, binary: false }, "This branch does not have the file."],
])("%s of a branch says there is nothing to show", async (_what, file, text) => {
  await openFiles();
  backend.commands.getBranchFileCommand = async () => file;

  useUi.getState().openBranchFile("old.ts", "main");

  expect(await screen.findByText(text)).toBeInTheDocument();
});
