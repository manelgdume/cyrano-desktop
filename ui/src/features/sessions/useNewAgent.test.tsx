import { act, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useUi } from "@/stores/ui";
import { sent, startBackend } from "@/test/backend";
import { project, session } from "@/test/fakeBackend";
import { renderHookWithQuery } from "@/test/render";
import { renderShell } from "@/test/renderShell";
import { useNewAgent } from "./useNewAgent";

test("a project's + opens a new session in it, which is not made until something is sent", async () => {
  renderShell({ projects: [project("p1", "api"), project("p2", "web")] });

  await userEvent.click(await screen.findByRole("button", { name: "New agent session in web" }));

  expect(await screen.findByRole("button", { name: "Project: web" })).toBeInTheDocument();
  expect(sent("startAgentSessionCommand")).toEqual([]);
});

test("without a project it is for the one of the session on screen", async () => {
  startBackend({
    projects: [project("p1", "api"), project("p2", "web")],
    sessions: [session({ id: "s1", projectId: "p2", status: "done" })],
  });
  useUi.setState({ activeId: "s1" });
  const { result } = renderHookWithQuery(useNewAgent);
  await waitFor(() => expect(result.current.canCreate).toBe(true));
  await waitFor(() => expect(sent("listSessionsCommand")).toHaveLength(1));

  act(() => result.current.create());

  expect(useUi.getState()).toMatchObject({ page: "main", activeId: null, homeProjectId: "p2" });
});

test("without projects there is nowhere to make a session", async () => {
  startBackend();

  const { result } = renderHookWithQuery(useNewAgent);

  await waitFor(() => expect(sent("listProjectsCommand")).toHaveLength(1));
  expect(result.current.canCreate).toBe(false);
});
