import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Session } from "@/ipc/api";
import { backend } from "@/test/backend";
import { project, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

/** Asks to remove the project `api`, there with `web`, from the sidebar. */
async function askToRemove(sessions: Session[]) {
  renderShell({ projects: [project("p1", "api"), project("p2", "web")], sessions });
  const row = await screen.findByRole("button", { name: "api", expanded: true });
  await userEvent.pointer({ keys: "[MouseRight]", target: row });
  const menu = await screen.findByRole("menu", { name: "Project" });
  await userEvent.click(within(menu).getByRole("menuitem", { name: "Remove project…" }));
  return screen.findByRole("dialog", { name: "Remove project" });
}

test("removing a project deletes its sessions and keeps the others", async () => {
  const landing = session({ id: "s2", projectId: "p2", title: "Landing" });
  const dialog = await askToRemove([session({ id: "s1", title: "Docs" }), landing]);
  expect(dialog).toHaveTextContent("stays on disk");

  await userEvent.click(within(dialog).getByRole("button", { name: "Remove project" }));

  await waitFor(() => expect(backend.projects.map((left) => left.id)).toEqual(["p2"]));
  expect(backend.sessions.map((left) => left.id)).toEqual(["s2"]);
  await waitFor(() => expect(screen.queryByText("Docs")).not.toBeInTheDocument());
});

test("it says how many agents will be stopped", async () => {
  const dialog = await askToRemove([
    session({ id: "s1", title: "Docs", status: "running" }),
    session({ id: "s2", title: "Tests", status: "done" }),
  ]);
  expect(dialog).toHaveTextContent("1 agent is working and will be stopped first.");
});
