import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

test("the mode picker changes the session's mode, and what the input asks for", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs" })] }, "s1");
  await userEvent.click(await screen.findByRole("button", { name: "Mode: Agent" }));
  const menu = await screen.findByRole("menu", { name: "Mode" });

  await userEvent.click(within(menu).getByRole("menuitem", { name: /^Ask/ }));

  await waitFor(() => expect(backend.sessions[0]!.agentMode).toBe("ask"));
  expect(screen.getByLabelText("Message for the agent")).toHaveAttribute(
    "placeholder",
    "Ask a question about the code…",
  );
});

test("Shift+Tab in the input goes through the modes, and round", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs", agentMode: "ask" })] }, "s1");
  await screen.findByRole("button", { name: "Mode: Ask" });

  await userEvent.click(screen.getByLabelText("Message for the agent"));
  await userEvent.keyboard("{Shift>}{Tab}{/Shift}");
  expect(await screen.findByRole("button", { name: "Mode: Plan" })).toBeInTheDocument();
  await userEvent.keyboard("{Shift>}{Tab}{/Shift}");
  expect(await screen.findByRole("button", { name: "Mode: Agent" })).toBeInTheDocument();

  expect(sent("updateSessionCommand")).toEqual([
    { sessionId: "s1", agentMode: "plan" },
    { sessionId: "s1", agentMode: "agent" },
  ]);
});
