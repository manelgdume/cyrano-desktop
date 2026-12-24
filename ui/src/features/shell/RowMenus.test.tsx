import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { sent } from "@/test/backend";
import { history, project, prompt, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const pick = async (menu: string, item: string) =>
  userEvent.click(
    within(await screen.findByRole("menu", { name: menu })).getByRole("menuitem", { name: item }),
  );

test("archiving a session removes it from the sidebar and the screen", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Old task", status: "done" })] });
  await userEvent.click(await screen.findByText("Old task"));

  await userEvent.click(screen.getByRole("button", { name: "Old task options" }));
  await pick("Session", "Archive");

  expect(await screen.findByText("No active sessions")).toBeInTheDocument();
  expect(screen.queryByRole("heading", { level: 1, name: "Old task" })).not.toBeInTheDocument();
});

test("a session that is working can be archived too", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Busy", status: "running" })] });
  await userEvent.click(await screen.findByRole("button", { name: "Busy options" }));

  await pick("Session", "Archive");

  await waitFor(() => expect(sent("archiveSessionCommand")).toEqual([{ sessionId: "s1" }]));
  expect(await screen.findByText("No active sessions")).toBeInTheDocument();
});

test("forking a session from the sidebar opens a copy of it, and the original stays", async () => {
  renderShell({
    sessions: [session({ id: "s1", title: "Old task", status: "done" })],
    histories: { s1: history([prompt("u1", "Add a cache")]) },
  });
  await userEvent.click(await screen.findByRole("button", { name: "Old task options" }));

  await pick("Session", "Fork");

  expect(await screen.findByRole("heading", { level: 1, name: /Old task \(fork\)/ })).toBeInTheDocument();
  expect(sent("forkSessionCommand")).toEqual([{ sessionId: "s1", messageId: null }]);
  expect(await screen.findByText("Add a cache", { selector: "p" })).toBeInTheDocument();
  expect(screen.getByText("Old task")).toBeInTheDocument();
});

test("right-clicking a session opens its menu", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs" })] });

  await userEvent.pointer({ keys: "[MouseRight]", target: await screen.findByText("Docs") });
  await pick("Session", "Delete session…");

  expect(await screen.findByRole("dialog", { name: "Delete session" })).toBeInTheDocument();
});

test("right-clicking a project opens its menu, which makes agents in it", async () => {
  renderShell({ projects: [project("p1", "api"), project("p2", "web")] });
  const row = await screen.findByRole("button", { name: "web", expanded: true });

  await userEvent.pointer({ keys: "[MouseRight]", target: row });
  await pick("Project", "New agent");

  expect(await screen.findByRole("button", { name: "Project: web" })).toBeInTheDocument();
});
