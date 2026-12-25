import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { SessionStatus } from "@/ipc/api";
import { startBackend } from "@/test/backend";
import { history, prompt, reply, session, toolCall, toolUse } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { TaskList } from "./TaskList";

/** The list of a session whose agent told these tasks. */
function openList(status: SessionStatus, ...statuses: string[]) {
  const tasks = statuses.map((state, index) => ({ content: `Step ${index + 1}`, status: state }));
  const call = toolCall({ id: "t1", name: "update_tasks", kind: "tasks", meta: { tasks } });
  const messages = [prompt("u1", "Fix it"), reply("a1", toolUse("t1", "update_tasks"))];
  startBackend({ histories: { s1: history(messages, [call]) } });
  renderWithQuery(<TaskList session={session({ id: "s1", status })} />);
}

test("the step the agent is at shows, and unfolds to all of them", async () => {
  openList("running", "done", "in_progress", "pending");
  const line = await screen.findByRole("button", { name: /1 of 3 tasks/ });
  expect(line).toHaveTextContent("Step 2");

  await userEvent.click(line);

  const steps = await screen.findAllByRole("listitem");
  expect(steps.map((step) => step.textContent)).toEqual(["Step 1", "Step 2", "Step 3"]);
  expect(within(steps[0]!).getByLabelText("Done")).toBeInTheDocument();
  expect(within(steps[1]!).getByLabelText("In progress")).toBeInTheDocument();
});

test("steps left undone stay when the agent stops", async () => {
  openList("stopped", "done", "pending");

  expect(await screen.findByRole("button", { name: /1 of 2 tasks/ })).toBeInTheDocument();
});
