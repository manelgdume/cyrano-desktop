import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { fileChange, repoStatus } from "@/test/fakeBackend";
import { openChanges, press, projectFolder } from "@/test/sourceControl";

test("a file is staged from its row", async () => {
  const panel = await openChanges({ changes: [fileChange("src/a.ts")] });
  expect(within(panel).getByText("a.ts")).toBeInTheDocument();

  await userEvent.click(within(panel).getByRole("button", { name: "Stage src/a.ts" }));

  await waitFor(() =>
    expect(sent("changeFilesCommand")).toEqual([{ ...projectFolder, action: "stage", paths: ["src/a.ts"] }]),
  );
});

test("a staged file moves to its new list before git answers", async () => {
  const panel = await openChanges({ changes: [fileChange("new.ts", { kind: "U" })] });
  let answer: (response: unknown) => void = () => {};
  backend.commands.changeFilesCommand = () => new Promise((resolve) => (answer = resolve));

  await userEvent.click(within(panel).getByRole("button", { name: "Stage new.ts" }));

  expect(await within(panel).findByRole("button", { name: "Unstage new.ts" })).toBeInTheDocument();
  expect(within(panel).getByText("A")).toBeInTheDocument(); // it was untracked, and now it is added
  answer({ status: repoStatus({ changes: [fileChange("new.ts", { kind: "A", staged: true })] }) });
});

test("a file that could not be staged goes back, and says why", async () => {
  const panel = await openChanges({ changes: [fileChange("a.ts")] });
  backend.commands.changeFilesCommand = async () => {
    throw { kind: "internal", message: "index.lock exists" };
  };

  await userEvent.click(within(panel).getByRole("button", { name: "Stage a.ts" }));

  expect(await within(panel).findByText("index.lock exists")).toBeInTheDocument();
  expect(await within(panel).findByRole("button", { name: "Stage a.ts" })).toBeInTheDocument();
});

test("a commit takes the message written", async () => {
  const panel = await openChanges({ changes: [fileChange("src/a.ts")] });

  await userEvent.type(within(panel).getByLabelText("Commit message"), "Fix a");
  await userEvent.click(within(panel).getByRole("button", { name: "Commit" }));

  await within(panel).findByText("Committed.");
  expect(sent("commitChangesCommand")).toEqual([
    { ...projectFolder, message: "Fix a", all: false, amend: false, signoff: false, push: false },
  ]);
  expect(within(panel).getByLabelText("Commit message")).toHaveValue("");
});

test("with nothing to commit and commits to send, the button syncs", async () => {
  const panel = await openChanges({ changes: [], ahead: 2 });

  await userEvent.click(within(panel).getByRole("button", { name: "Sync 2" }));

  await within(panel).findByText("Branch is in sync.");
  expect(sent("syncBranchCommand")).toEqual([{ ...projectFolder, action: { type: "sync" } }]);
});

test("discarding a file asks first", async () => {
  const panel = await openChanges({ changes: [fileChange("src/a.ts")] });

  await userEvent.click(within(panel).getByRole("button", { name: /^Discard .*src\/a\.ts/ }));
  await screen.findByRole("dialog", { name: "Discard changes in a.ts?" });
  expect(sent("changeFilesCommand")).toEqual([]);
  await press("Discard changes in a.ts?", "Discard");

  await waitFor(() =>
    expect(sent("changeFilesCommand")).toEqual([
      { ...projectFolder, action: "discard", paths: ["src/a.ts"] },
    ]),
  );
});

test("changes can be seen as a tree, with actions on whole folders", async () => {
  const changes = [fileChange("src/app/a.ts"), fileChange("src/app/b.ts"), fileChange("c.ts")];
  const panel = await openChanges({ changes });
  await userEvent.click(within(panel).getByRole("button", { name: "More source control actions" }));
  await userEvent.click(await within(panel).findByRole("menuitem", { name: "View & sort" }));

  await userEvent.click(await screen.findByRole("menuitemradio", { name: "View as tree" }));
  await userEvent.keyboard("{Escape}");
  await userEvent.click(await within(panel).findByRole("button", { name: "Stage src/app" }));

  await waitFor(() =>
    expect(sent("changeFilesCommand")).toEqual([
      { ...projectFolder, action: "stage", paths: ["src/app/a.ts", "src/app/b.ts"] },
    ]),
  );
});

test("an agent's worktree stays on its branch", async () => {
  const panel = await openChanges({}, { worktreePath: "/wt/s1", branch: "main" });

  expect(within(panel).queryByRole("button", { name: "Branch: main" })).not.toBeInTheDocument();
});
