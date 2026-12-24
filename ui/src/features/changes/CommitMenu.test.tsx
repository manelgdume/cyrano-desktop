import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { openChanges, pick, press, projectFolder } from "@/test/sourceControl";

const MENU = "More ways to commit";
const plain = { ...projectFolder, message: "", all: false, amend: false, signoff: false, push: false };

const write = (panel: HTMLElement, message: string) =>
  userEvent.type(within(panel).getByLabelText("Commit message"), message);

test.each([
  ["Commit staged", {}, "Committed."],
  ["Commit all", { all: true }, "Committed."],
  ["Commit & push", { push: true }, "Committed and pushed."],
  ["Commit & sync", {}, "Committed and synced."],
])("%s", async (item, options, notice) => {
  const panel = await openChanges();
  await write(panel, "All of it");

  await pick(panel, MENU, item);

  await within(panel).findByText(notice);
  expect(sent("commitChangesCommand")).toEqual([{ ...plain, message: "All of it", ...options }]);
  expect(sent("syncBranchCommand")).toHaveLength(item === "Commit & sync" ? 1 : 0);
});

test("a commit whose push failed says both", async () => {
  const panel = await openChanges();
  backend.commands.commitChangesCommand = async () => ({ pushError: "no network" });

  await pick(panel, MENU, "Commit & push");

  expect(await within(panel).findByText("Committed, but the push failed: no network")).toBeInTheDocument();
});

test("amending adds what is staged to the last commit, keeping its message", async () => {
  const panel = await openChanges();

  await pick(panel, MENU, "Amend last commit");

  await within(panel).findByText("Last commit amended.");
  expect(sent("commitChangesCommand")).toEqual([{ ...plain, amend: true }]);
});

test("amending with nothing staged nor written says what is missing", async () => {
  const panel = await openChanges({ changes: [] });

  await pick(panel, MENU, "Amend last commit");

  expect(await within(panel).findByText(/^Stage the changes to add/)).toBeInTheDocument();
  expect(sent("commitChangesCommand")).toEqual([]);
});

test("amending a pushed commit asks first", async () => {
  const panel = await openChanges({ ahead: 0 });

  await pick(panel, MENU, "Amend last commit");
  await press("Amend a pushed commit?", "Cancel");

  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent("commitChangesCommand")).toEqual([]);
});

test("undoing a pushed commit asks first, and brings its message back", async () => {
  const panel = await openChanges({ ahead: 0 });

  await pick(panel, MENU, "Undo last commit");
  await screen.findByRole("dialog", { name: "Undo a pushed commit?" });
  expect(sent("undoCommitCommand")).toEqual([]);
  await press("Undo a pushed commit?", "Undo commit");

  await waitFor(() =>
    expect(within(panel).getByLabelText("Commit message")).toHaveValue("the undone message"),
  );
});

test("undoing keeps the message being written", async () => {
  const panel = await openChanges();
  await write(panel, "Mine");

  await pick(panel, MENU, "Undo last commit");

  await within(panel).findByText("Last commit undone. Its changes are staged.");
  expect(within(panel).getByLabelText("Commit message")).toHaveValue("Mine");
});
