import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useUi } from "@/stores/ui";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const openInbox = async (name: string) =>
  userEvent.click(
    await within(screen.getByRole("navigation", { name: "Primary" })).findByRole("button", { name }),
  );

test("a session in the inbox opens its chat", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Fix login", status: "needs_permission" })] });
  await openInbox("Inbox, 1");
  expect(await screen.findByRole("heading", { level: 1, name: "Inbox" })).toBeInTheDocument();

  const group = screen.getByRole("region", { name: "Needs permission" });
  await userEvent.click(within(group).getByRole("button", { name: /Fix login/ }));

  expect(await screen.findByRole("heading", { level: 1, name: "Fix login" })).toBeInTheDocument();
  expect(screen.queryByRole("heading", { level: 1, name: "Inbox" })).not.toBeInTheDocument();
});

test("what waits for permission comes before the questions, and those before what is done", async () => {
  renderShell({
    sessions: [
      session({ id: "a", title: "Finished", status: "done" }),
      session({ id: "b", title: "Question", status: "waiting_user" }),
      session({ id: "c", title: "Permission", status: "needs_permission" }),
      session({ id: "d", title: "Busy", status: "running" }),
    ],
  });

  await openInbox("Inbox, 3");

  await screen.findByText("3 sessions");
  const rows = screen.getAllByRole("listitem").map((row) => row.textContent);
  expect(rows).toEqual([
    expect.stringContaining("Permission"),
    expect.stringContaining("Question"),
    expect.stringContaining("Finished"),
  ]);
});

test("an inbox with nothing in it says so", async () => {
  useUi.setState({ page: "inbox" });

  renderShell();

  expect(await screen.findByText("Nothing needs you right now")).toBeInTheDocument();
});
