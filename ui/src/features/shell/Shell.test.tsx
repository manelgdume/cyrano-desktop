import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { terminalTab, useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const done = () => session({ id: "done", title: "Fix login", status: "done" });

test("moving to another session deletes the one left empty", async () => {
  renderShell({ sessions: [done(), session({ id: "empty" })] }, "empty");
  await screen.findByRole("heading", { level: 1, name: "New agent" });

  await userEvent.click(screen.getByText("Fix login"));

  expect(await screen.findByRole("heading", { level: 1, name: "Fix login" })).toBeInTheDocument();
  await waitFor(() => expect(backend.sessions.map((left) => left.id)).toEqual(["done"]));
  const sidebar = screen.getByRole("complementary", { name: "Projects" });
  await waitFor(() => expect(within(sidebar).queryByText("New agent")).not.toBeInTheDocument());
});

test("a session with a conversation, or rewound to its first prompt, stays when it is left", async () => {
  const rewound = session({ id: "rewound", title: "Add cache", worktreePath: "/wt/api-1" });
  renderShell({ sessions: [done(), rewound, session({ id: "empty" })] }, "rewound");
  const sidebar = within(screen.getByRole("complementary", { name: "Projects" }));
  const open = async (title: string) => {
    await userEvent.click(sidebar.getByText(title));
    await screen.findByRole("heading", { level: 1, name: title });
  };
  await screen.findByRole("heading", { level: 1, name: "Add cache" });

  await open("Fix login");
  await open("New agent");
  // Leaving this one does delete it, after the other two had their turn.
  await open("Fix login");

  await waitFor(() => expect(sent("deleteSessionCommand")).toEqual([{ sessionId: "empty" }]));
  expect(backend.sessions.map((left) => left.id)).toEqual(["done", "rewound"]);
});

test("what was open of sessions and terminals that no longer exist is forgotten", async () => {
  useUi.setState({ panelTabs: ["changes", terminalTab("gone")], panelTab: terminalTab("gone") });

  renderShell({ sessions: [done()] }, "gone-too");

  await waitFor(() =>
    expect(useUi.getState()).toMatchObject({ activeId: null, panelTabs: ["changes"], panelTab: "changes" }),
  );
});
