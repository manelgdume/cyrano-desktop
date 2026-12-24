import { open } from "@tauri-apps/plugin-dialog";
import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { useUi } from "@/stores/ui";
import { project, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

test("a folder picker that fails is told in the sidebar, which opens for it", async () => {
  useUi.setState({ leftOpen: false });
  vi.mocked(open).mockRejectedValueOnce(new Error("The folder picker could not open"));
  renderShell({ projects: [] });

  await userEvent.click(await screen.findByRole("button", { name: /open folder/i }));

  const sidebar = await screen.findByRole("complementary", { name: "Projects" });
  expect(await within(sidebar).findByText("The folder picker could not open")).toBeInTheDocument();
});

test("sessions are grouped by project, with no status badge on the project", async () => {
  renderShell({
    projects: [project("p1", "cyrano-api"), project("p2", "docs")],
    sessions: [
      session({ id: "a", title: "Fix session refresh race", status: "running" }),
      session({ id: "b", title: "Migrate to React 19", status: "needs_permission" }),
      session({ id: "c", title: "Redesign onboarding", status: "waiting_user" }),
    ],
  });

  const sidebar = screen.getByRole("complementary", { name: "Projects" });
  expect(await within(sidebar).findByText("Fix session refresh race")).toBeInTheDocument();
  expect(within(sidebar).getByText("needs permission")).toBeInTheDocument();
  expect(within(sidebar).queryByLabelText(/need attention/)).not.toBeInTheDocument();
  expect(within(sidebar).getByText("No active sessions")).toBeInTheDocument(); // docs
  expect(screen.getByText("1 running")).toBeInTheDocument();
});
