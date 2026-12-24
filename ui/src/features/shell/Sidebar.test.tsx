import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { defaultSettings, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const primary = () => within(screen.getByRole("navigation", { name: "Primary" }));

test("the sidebar stays on the plugins page, with one button to add a project", async () => {
  renderShell();

  await userEvent.click(primary().getByRole("button", { name: "Plugins" }));

  expect(await screen.findByRole("heading", { name: "Plugins" })).toBeInTheDocument();
  const projects = screen.getByRole("complementary", { name: "Projects" });
  expect(within(projects).getAllByRole("button", { name: "Add project" })).toHaveLength(1);
});

test("New session leaves the inbox for the screen of a new session", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Fix login", status: "needs_permission" })] });
  await userEvent.click(await screen.findByRole("button", { name: "Inbox, 1" }));
  await screen.findByRole("heading", { level: 1, name: "Inbox" });

  await userEvent.click(primary().getByRole("button", { name: /New session/ }));

  expect(await screen.findByRole("heading", { level: 1, name: "New session" })).toBeInTheDocument();
});

test("the user is at the bottom, with the settings and help", async () => {
  renderShell({ settings: { ...defaultSettings, profileName: "Ada" } });

  expect(await screen.findByRole("button", { name: "Ada: settings and help" })).toBeInTheDocument();
});

test("the sidebar can be resized from its edge", async () => {
  renderShell();
  const handle = screen.getByRole("separator", { name: "Resize sidebar" });

  handle.focus();
  await userEvent.keyboard("{ArrowRight}{ArrowRight}");

  expect(handle).toHaveAttribute("aria-valuenow", "288");
});
