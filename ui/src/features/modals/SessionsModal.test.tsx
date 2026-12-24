import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useUi } from "@/stores/ui";
import { backend, sent, startBackend } from "@/test/backend";
import { project, session } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { SessionsModal } from "./SessionsModal";

/** The list, over a backend with sessions in each state. */
async function openList() {
  startBackend({
    projects: [project("p1", "api")],
    sessions: [
      session({ id: "a", title: "Old", status: "done", updatedAt: "2026-01-01T00:00:00Z" }),
      session({ id: "b", title: "Recent", status: "done", updatedAt: "2026-01-02T00:00:00Z" }),
      session({ id: "c", title: "Asking", status: "needs_permission" }),
      session({ id: "d", title: "Busy", status: "running" }),
    ],
  });
  renderWithQuery(<SessionsModal />);
  await screen.findByText("Busy");
}

test("the agents that work come first, then the last used", async () => {
  await openList();

  const titles = screen.getAllByText(/^(Old|Recent|Asking|Busy)$/);

  expect(titles.map((title) => title.textContent)).toEqual(["Busy", "Asking", "Recent", "Old"]);
  expect(await screen.findByText("2 active · up to 4 in parallel")).toBeInTheDocument();
});

test("only what works can be stopped, one by one or all at once", async () => {
  await openList();
  expect(screen.getAllByRole("button", { name: /^Stop / }).map((button) => button.textContent)).toEqual([
    "Stop all",
    "Stop",
    "Stop",
  ]);

  await userEvent.click(screen.getByRole("button", { name: "Stop Busy" }));
  await waitFor(() => expect(screen.queryByRole("button", { name: "Stop Busy" })).not.toBeInTheDocument());
  expect(sent("stopSessionCommand")).toEqual([{ sessionId: "d" }]);
  await userEvent.click(screen.getByRole("button", { name: "Stop all" }));

  await waitFor(() => expect(screen.getByRole("button", { name: "Stop all" })).toBeDisabled());
});

test("a stop that fails is told", async () => {
  await openList();
  backend.commands.stopSessionCommand = async () => {
    throw { kind: "internal", message: "It does not answer" };
  };

  await userEvent.click(screen.getByRole("button", { name: "Stop Busy" }));

  expect(await screen.findByRole("alert")).toHaveTextContent("It does not answer");
});

test("picking a session closes the list and opens it", async () => {
  useUi.setState({ modal: "sessions" });
  await openList();

  await userEvent.click(screen.getByRole("button", { name: /^Recent/ }));

  expect(useUi.getState()).toMatchObject({ modal: null, activeId: "b" });
});
