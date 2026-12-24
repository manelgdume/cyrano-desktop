import { open } from "@tauri-apps/plugin-dialog";
import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { backend, sent } from "@/test/backend";
import { project, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const send = async (text: string) =>
  userEvent.type(await screen.findByLabelText("Message for the agent"), `${text}{Enter}`);

/** Another effort and back to the default one, fast, and a smaller context. */
async function chooseModelOptions() {
  await userEvent.click(await screen.findByRole("button", { name: /^Model:/ }));
  const panel = await screen.findByRole("group", { name: "Opus 5.5 options" });
  await userEvent.click(within(panel).getByRole("button", { name: "Extra high" }));
  await userEvent.click(within(panel).getByRole("button", { name: "Compact at 200K" }));
  await userEvent.click(within(panel).getByRole("button", { name: /Use default/ }));
  await userEvent.keyboard("{Escape}");
  await userEvent.click(screen.getByRole("button", { name: "Fast mode" }));
}

test("without projects it asks for a folder, and goes to the project made with it", async () => {
  vi.mocked(open).mockResolvedValueOnce("/code/new-app");
  renderShell({ projects: [] });

  expect(await screen.findByRole("heading", { name: "Start with a project" })).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: /open folder/i }));

  const sidebar = screen.getByRole("complementary", { name: "Projects" });
  expect(await within(sidebar).findByText("new-app")).toBeInTheDocument();
  expect(await screen.findByRole("button", { name: "Project: new-app" })).toBeInTheDocument();
});

test("a new agent can be for another project", async () => {
  renderShell({ projects: [project("p1", "api"), project("p2", "web")] });

  await userEvent.click(await screen.findByRole("button", { name: "Project: api" }));
  await userEvent.click(await screen.findByRole("menuitem", { name: "web" }));
  await send("Fix the login race");

  await waitFor(() =>
    expect(sent("startAgentSessionCommand")).toEqual([{ projectId: "p2", title: null, baseBranch: null }]),
  );
});

test("a prompt on the landing starts an agent and shows the conversation", async () => {
  renderShell();

  await send("Fix the login race");

  expect(await screen.findByText("Fix the login race", { selector: "p" })).toBeInTheDocument();
  expect(screen.getByRole("heading", { level: 1, name: /Fix the login race/ })).toBeInTheDocument();
  expect(backend.sessions).toHaveLength(1);
  expect(sent("sendMessageCommand")).toEqual([
    { sessionId: backend.sessions[0]!.id, text: "Fix the login race", attachments: [] },
  ]);
});

test("the input has no tabs: sessions are picked in the sidebar", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs", status: "done" })] }, "s1");

  await screen.findByRole("heading", { level: 1, name: "Docs" });

  expect(screen.queryByRole("tablist", { name: "Agents and terminals" })).not.toBeInTheDocument();
});

test("what was chosen on the landing is applied to the session it creates", async () => {
  renderShell();

  await chooseModelOptions();
  expect(sent("updateSessionCommand")).toEqual([]);
  await send("Fix the login race");

  await waitFor(() => expect(sent("sendMessageCommand")).toHaveLength(1));
  expect(sent("updateSessionCommand")).toEqual([
    {
      sessionId: backend.sessions[0]!.id,
      effort: { type: "reset" },
      fast: true,
      compactAt: { type: "set", value: 200_000 },
    },
  ]);
  expect(backend.sessions[0]).toMatchObject({ effort: null, fast: true, compactAt: 200_000 });
});

test("once a session is made, the next one starts from the defaults", async () => {
  renderShell();
  await userEvent.keyboard("{Shift>}{Tab}{/Shift}");
  await screen.findByRole("button", { name: "Mode: Ask" });
  await send("How does login work?");
  await screen.findByText("How does login work?", { selector: "p" });

  await userEvent.click(screen.getByRole("button", { name: "New agent session in api" }));

  expect(await screen.findByRole("button", { name: "Mode: Agent" })).toBeInTheDocument();
});

test("an idea is written in the input, with its mode, and is not sent", async () => {
  renderShell();

  await userEvent.click(await screen.findByRole("button", { name: "Plan an improvement" }));

  const input = screen.getByLabelText("Message for the agent");
  expect(input).toHaveValue("Propose a plan for the improvement this project needs most.");
  expect(input).toHaveFocus();
  expect(screen.getByRole("button", { name: "Mode: Plan" })).toBeInTheDocument();
  await waitFor(() => expect(screen.queryByRole("list", { name: "Ideas to start" })).not.toBeInTheDocument());
  expect(sent("startAgentSessionCommand")).toEqual([]);
});

test("a session without prompts has the same screen, for its project", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Add cache", worktreePath: "/wt/api-1" })] }, "s1");

  await screen.findByRole("heading", { name: "What should we work on?" });

  expect(screen.queryByRole("button", { name: "Project: api" })).not.toBeInTheDocument();
});

test("a session with a conversation does not show the screen of a new one", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs", status: "done" })] }, "s1");

  await screen.findByRole("heading", { level: 1, name: "Docs" });

  expect(screen.queryByRole("heading", { name: "What should we work on?" })).not.toBeInTheDocument();
  expect(screen.queryByRole("list", { name: "Ideas to start" })).not.toBeInTheDocument();
});
