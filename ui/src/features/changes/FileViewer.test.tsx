import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { FileView } from "@/ipc/api";
import type { FileMode } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { repoStatus } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { renderShell } from "@/test/renderShell";
import { FileViewer } from "./FileViewer";

const scope = { projectId: "p1", sessionId: null };
const same = { added: 0, removed: 0, hunks: [] };

/** Files that hold `# api`, less what `fields` says, and can be saved. */
function serveFiles(fields: Partial<FileView> = {}) {
  backend.commands.getFileViewCommand = async () => ({
    path: "README.md",
    worktree: "# api\n",
    binary: false,
    staged: same,
    unstaged: same,
    ...fields,
  });
  backend.commands.saveFileCommand = async () => null;
}

const openFile = (mode: FileMode) =>
  renderWithQuery(<FileViewer scope={scope} path="README.md" mode={mode} branch="main" />);

test("a file opened from Files opens in the editor, ready to type", async () => {
  renderShell({ status: repoStatus() });
  backend.commands.listFilesCommand = async () => ({ files: ["README.md"] });
  serveFiles();
  await userEvent.click(await screen.findByRole("button", { name: "Open in side panel" }));
  await userEvent.click(await screen.findByRole("menuitem", { name: "Files" }));
  const panel = await screen.findByRole("region", { name: "Files" });

  await userEvent.click(await within(panel).findByRole("treeitem", { name: /README\.md/ }));

  const editor = await screen.findByRole("textbox", { name: "Edit README.md" });
  expect(editor).toHaveValue("# api\n");
  expect(editor).toHaveFocus();
});

test("the editor saves by itself, without a button", async () => {
  serveFiles();
  openFile("edit");
  const editor = await screen.findByRole("textbox", { name: "Edit README.md" });
  expect(screen.queryByRole("group", { name: "File view" })).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Save" })).not.toBeInTheDocument();

  await userEvent.type(editor, "Notes");

  await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("Saved"), { timeout: 3000 });
  expect(sent("saveFileCommand")).toEqual([{ ...scope, path: "README.md", content: "# api\nNotes" }]);
});

test("a file that could not be saved says why", async () => {
  serveFiles();
  backend.commands.saveFileCommand = async () => {
    throw { kind: "internal", message: "The disk is full" };
  };
  openFile("edit");

  await userEvent.type(await screen.findByRole("textbox"), "!{Control>}s{/Control}");

  await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("Not saved: The disk is full"));
});

test.each<[string, FileMode, Partial<FileView>, string]>([
  ["binary file", "edit", { binary: true, worktree: null }, "Binary file: no preview."],
  ["deleted file", "edit", { worktree: null }, "The file was deleted in the working tree."],
  ["file with no changes", "diff", {}, "No changes in this file."],
])("a %s opened to %s says there is nothing to show", async (_what, mode, fields, text) => {
  serveFiles(fields);

  openFile(mode);

  expect(await screen.findByText(text)).toBeInTheDocument();
  expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
});

test("a diff counts its lines, staged or not", async () => {
  const diff = {
    added: 2,
    removed: 1,
    hunks: [
      { header: "@@", lines: [{ kind: "added" as const, oldLine: null, newLine: 1, text: "a new line" }] },
    ],
  };
  serveFiles({ staged: diff, unstaged: diff });

  openFile("diff");

  await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("+4 −2"));
  expect(screen.getAllByText(/a new line/)).toHaveLength(2);
});
