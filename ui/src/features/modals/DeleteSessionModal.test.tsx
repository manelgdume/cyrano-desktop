import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Session, Terminal } from "@/ipc/api";
import { terminalTab, useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { session, terminal } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

/** Asks to delete the first of `sessions`, which is on screen, from the sidebar. */
async function askToDelete(sessions: Session[], terminals: Terminal[] = []) {
  const [target] = sessions;
  renderShell({ sessions, terminals }, target!.id);
  await userEvent.click(await screen.findByRole("button", { name: `${target!.title} options` }));
  const menu = await screen.findByRole("menu", { name: "Session" });
  await userEvent.click(within(menu).getByRole("menuitem", { name: "Delete session…" }));
  return screen.findByRole("dialog", { name: "Delete session" });
}

const busy = () => session({ id: "s1", title: "Busy", status: "running", worktreePath: "/wt/s1" });

test("deleting a session says first what goes and what stays", async () => {
  const dialog = await askToDelete([busy()]);

  expect(dialog).toHaveTextContent("uncommitted changes included");
  expect(dialog).toHaveTextContent("agent/s1");
  expect(dialog).toHaveTextContent("The agent will be stopped first.");
});

test("deleting a running agent takes it off the screen, with its worktree's terminals", async () => {
  const inside = terminal({ id: "t1", cwd: "/wt/s1" });
  useUi.setState({ panelTabs: ["changes", terminalTab("t1")] });
  const dialog = await askToDelete([busy(), session({ id: "s2", title: "Keep me" })], [inside]);

  await userEvent.click(within(dialog).getByRole("button", { name: "Delete session" }));

  await waitFor(() => expect(dialog).not.toBeInTheDocument());
  expect(sent("deleteSessionCommand")).toEqual([{ sessionId: "s1" }]);
  expect(backend.sessions.map((left) => left.id)).toEqual(["s2"]);
  await waitFor(() => expect(useUi.getState()).toMatchObject({ activeId: null, panelTabs: ["changes"] }));
});

test("cancel keeps the session", async () => {
  const dialog = await askToDelete([session({ id: "s1", title: "Docs" })]);

  await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));

  await waitFor(() => expect(dialog).not.toBeInTheDocument());
  expect(sent("deleteSessionCommand")).toEqual([]);
  expect(backend.sessions).toHaveLength(1);
});
