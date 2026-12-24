import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { history, prompt, reply, session, toolCall, toolUse } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

/** A session in plan mode that proposed `plans`, one after each prompt; the card of the last. */
async function openPlan(...plans: string[]) {
  const messages = plans.flatMap((plan, index) => [
    prompt(`u${index}`, index ? "Revise the plan. Keep the old API" : "Plan the cache"),
    reply(`a${index}`, toolUse(`t${index}`, "present_plan", { plan })),
  ]);
  const calls = plans.map((plan, index) =>
    toolCall({ id: `t${index}`, name: "present_plan", kind: "plan", meta: { plan } }),
  );
  const agent = session({ id: "s1", title: "Plan it", status: "waiting_user", agentMode: "plan" });
  renderShell({ sessions: [agent], histories: { s1: history(messages, calls) } }, "s1");
  return screen.findByRole("region", { name: "Plan" });
}

test("a plan from plan mode runs in agent mode from its card", async () => {
  const card = await openPlan("1. Add a cache to `api.rs`");
  expect(within(card).getByText(/Add a cache to/)).toBeInTheDocument();

  await userEvent.click(within(card).getByRole("button", { name: "Run in agent mode" }));

  await waitFor(() =>
    expect(sent("sendMessageCommand")).toEqual([
      { sessionId: "s1", text: "Implement the plan you proposed." },
    ]),
  );
  expect(backend.sessions[0]!.agentMode).toBe("agent");
});

test("a plan already answered can't be run nor revised", async () => {
  await userEvent.click(
    within(await openPlan("1. Add a cache")).getByRole("button", { name: "Run in agent mode" }),
  );

  const plan = () => within(screen.getByRole("region", { name: "Plan" }));

  await waitFor(() =>
    expect(plan().queryByRole("button", { name: "Run in agent mode" })).not.toBeInTheDocument(),
  );
  expect(plan().queryByRole("button", { name: "Revise" })).not.toBeInTheDocument();
});

test("a plan is revised with feedback, still in plan mode", async () => {
  const card = await openPlan("1. Add a cache");

  await userEvent.click(within(card).getByRole("button", { name: "Revise" }));
  const feedback = within(card).getByLabelText("What should change in the plan");
  await userEvent.type(feedback, "Add tests first{Enter}");

  await waitFor(() =>
    expect(sent("sendMessageCommand")).toEqual([
      { sessionId: "s1", text: "Revise the plan. Add tests first" },
    ]),
  );
  expect(backend.sessions[0]!.agentMode).toBe("plan");
  await waitFor(() => expect(within(card).queryByRole("button", { name: "Revise" })).not.toBeInTheDocument());
});

test("Escape leaves the feedback, and a blank one is not sent", async () => {
  const card = await openPlan("1. Add a cache");
  await userEvent.click(within(card).getByRole("button", { name: "Revise" }));

  await userEvent.type(within(card).getByLabelText("What should change in the plan"), " {Enter}");
  expect(sent("sendMessageCommand")).toEqual([]);
  await userEvent.keyboard("{Escape}");

  expect(await within(card).findByRole("button", { name: "Run in agent mode" })).toBeInTheDocument();
});

test("earlier versions of a plan are folded, and can't be acted on", async () => {
  const card = await openPlan("1. Rewrite the API", "1. Add a cache behind the old API");
  expect(within(card).getByText(/behind the old API/)).toBeInTheDocument();

  const earlier = screen.getByRole("region", { name: "Earlier plan" });

  expect(within(earlier).getByRole("button", { name: /Earlier plan/ })).toHaveAttribute(
    "aria-expanded",
    "false",
  );
  expect(within(earlier).queryByRole("button", { name: "Revise" })).not.toBeInTheDocument();
});
