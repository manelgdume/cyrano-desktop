import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useUi } from "@/stores/ui";
import { sent } from "@/test/backend";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

test("Ctrl+N opens a new session in the current project", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs", status: "done" })] }, "s1");
  await screen.findByRole("heading", { level: 1, name: "Docs" });

  await userEvent.keyboard("{Control>}n{/Control}");

  expect(await screen.findByRole("button", { name: "Project: api" })).toBeInTheDocument();
});

test("Ctrl+` opens a terminal in the worktree of the agent on screen", async () => {
  const agent = session({ id: "s1", title: "Docs", status: "done", worktreePath: "/wt/s1" });
  renderShell({ sessions: [agent] }, "s1");
  await screen.findByRole("heading", { level: 1, name: "Docs" });

  await userEvent.keyboard("{Control>}`{/Control}");

  await waitFor(() =>
    expect(sent("openTerminalCommand")).toEqual([{ projectId: "p1", inSession: "s1", cols: 100, rows: 30 }]),
  );
});

test.each([
  ["{Control>}b{/Control}", { leftOpen: false }],
  ["{Meta>}b{/Meta}", { leftOpen: false }],
  ["{Control>}j{/Control}", { rightOpen: false }],
  ["{Control>}k{/Control}", { modal: "search" }],
  ["{Control>}k{/Control}{Control>}k{/Control}", { modal: null }],
  ["{Control>}/{/Control}", { modal: "shortcuts" }],
  ["{Control>},{/Control}", { modal: "settings" }],
  ["{Control>}{Shift>}b{/Shift}{/Control}", { leftOpen: true }],
  ["{Control>}{Alt>}b{/Alt}{/Control}", { leftOpen: true }],
  ["b", { leftOpen: true }],
])("%s leaves %o", async (keys, expected) => {
  renderShell();
  await screen.findByRole("button", { name: "Project: api" });

  await userEvent.keyboard(keys);

  expect(useUi.getState()).toMatchObject(expected);
});
