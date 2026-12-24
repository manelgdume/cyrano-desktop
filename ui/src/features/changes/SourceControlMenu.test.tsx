import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { sent } from "@/test/backend";
import { openChanges, pick, pickIn, press, projectFolder } from "@/test/sourceControl";

const MENU = "More source control actions";

test("the menu is used from the keyboard", async () => {
  const panel = await openChanges();
  await userEvent.click(within(panel).getByRole("button", { name: MENU }));
  (await within(panel).findByRole("menuitem", { name: "Commit" })).focus();

  await userEvent.keyboard("{ArrowDown}{ArrowRight}");
  await waitFor(() => expect(screen.getByRole("menuitem", { name: "Stage all" })).toHaveFocus());
  await userEvent.keyboard("{ArrowDown}");
  expect(screen.getByRole("menuitem", { name: "Unstage all" })).toHaveFocus();
  await userEvent.keyboard("{ArrowLeft}");

  expect(within(panel).getByRole("menuitem", { name: "Changes" })).toHaveFocus();
});

test("the menu shows the git output", async () => {
  const panel = await openChanges();

  await pick(panel, MENU, "Show git output");

  expect(await screen.findByText("git fetch -q origin")).toBeInTheDocument();
});

test("discarding everything waits for the answer", async () => {
  const panel = await openChanges();

  await pickIn(panel, "Changes", "Discard all");
  await press("Discard every change?", "Cancel");
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent("changeFilesCommand")).toEqual([]);

  await pickIn(panel, "Changes", "Discard all");
  await press("Discard every change?", "Discard");
  await waitFor(() =>
    expect(sent("changeFilesCommand")).toEqual([{ ...projectFolder, action: "discard", paths: [] }]),
  );
});

test.each([
  ["Fetch", "fetch", "Nothing new on the remote."],
  [/^Push/, "push", "Pushed."],
  ["Pull", "pull", "Pulled."],
])("%s does only that", async (item, type, notice) => {
  const panel = await openChanges();

  await pick(panel, MENU, item);

  await within(panel).findByText(notice);
  expect(sent("syncBranchCommand")).toEqual([{ ...projectFolder, action: { type } }]);
});

test("forcing a push asks first", async () => {
  const panel = await openChanges();

  await pickIn(panel, "Pull, push", "Force push");
  await screen.findByRole("dialog", { name: "Force push main?" });
  expect(sent("syncBranchCommand")).toEqual([]);
  await press("Force push main?", "Force push");

  await waitFor(() =>
    expect(sent("syncBranchCommand")).toEqual([{ ...projectFolder, action: { type: "force_push" } }]),
  );
});
