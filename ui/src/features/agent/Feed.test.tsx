import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { AgentRunEnd, SessionStatus } from "@/ipc/api";
import { history, lastRun, opus, prompt, reply, session, toolCall, toolUse } from "@/test/fakeBackend";
import { emit } from "@/test/render";
import { renderShell } from "@/test/renderShell";

/** A session where the user asked something, as it is shown. */
async function openFeed(status: SessionStatus = "running", end: AgentRunEnd | null = null) {
  renderShell(
    {
      sessions: [session({ id: "s1", title: "Refactor", status, end, model: opus.key })],
      histories: { s1: history([prompt("u1", "Rename the helper")]) },
    },
    "s1",
  );
  await screen.findByText("Rename the helper");
}

const write = (text: string) => emit("assistantDeltaEventResponse", { sessionId: "s1", kind: "text", text });

test("a reply shows as it is written, in the place of Working…", async () => {
  await openFeed();
  expect(await screen.findByText("Working…")).toBeInTheDocument();

  write("Looking at ");
  write("`utils.ts`");

  expect(await screen.findByText("utils.ts")).toBeInTheDocument();
  expect(screen.queryByText("Working…")).not.toBeInTheDocument();
});

test("a stored reply takes the place of the one being written", async () => {
  await openFeed();
  write("Looking at `utils.ts`");
  await screen.findByText("utils.ts");

  emit("messageAddedEventResponse", { message: reply("a1", "Looking at `utils.ts`") });

  expect(screen.getAllByText("utils.ts")).toHaveLength(1);
});

test("a reply shows how long it thought and what its tools found, without a header", async () => {
  await openFeed();

  emit("messageAddedEventResponse", {
    message: reply(
      "a1",
      { type: "thinking", text: "Need to find usages", durationMs: 6000 },
      "Looking at `utils.ts`",
      toolUse("t1", "read_file", { path: "src/utils.ts" }),
    ),
  });
  emit("toolCallUpdatedEventResponse", {
    call: toolCall({ id: "t1", name: "read_file", kind: "read", meta: { path: "src/utils.ts", lines: 184 } }),
  });

  expect(await screen.findByRole("button", { name: /Thought for 6 s/ })).toBeInTheDocument();
  expect(screen.getByText("184 lines")).toBeInTheDocument();
  expect(screen.getAllByText("Opus 5.5")).toHaveLength(1); // the model picker only
});

test("what stopped the agent is told", async () => {
  await openFeed();
  const end: AgentRunEnd = { type: "failed", message: "No API key for Anthropic." };

  emit("agentRunUpdatedEventResponse", { run: lastRun(session({ id: "s1", status: "stopped", end })) });

  expect(await screen.findByRole("alert")).toHaveTextContent("No API key for Anthropic.");
});

test("what stopped the agent is still told when the app opens again", async () => {
  await openFeed("stopped", { type: "failed", message: "No API key for Anthropic." });

  expect(await screen.findByRole("alert")).toHaveTextContent("No API key for Anthropic.");
});

test("an agent the user stopped has nothing to tell", async () => {
  await openFeed("stopped", { type: "stopped" });

  expect(screen.queryByRole("alert")).not.toBeInTheDocument();
});

test("a session waiting for its turn says so", async () => {
  await openFeed("queued");

  expect(await screen.findByText("Queued until an agent slot is free…")).toBeInTheDocument();
});

test("a provider that fails says why while it is tried again, and the half reply goes", async () => {
  await openFeed();
  write("Looking at `utils.ts`");
  await screen.findByText("utils.ts");

  emit("agentActivityChangedEventResponse", {
    sessionId: "s1",
    activity: { type: "retrying", retry: 2, retries: 5, waitMs: 4000, reason: "Overloaded" },
  });

  expect(await screen.findByText("The provider failed. Trying again (2 of 5)…")).toBeInTheDocument();
  expect(screen.getByText("Overloaded")).toBeInTheDocument();
  expect(screen.queryByText("utils.ts")).not.toBeInTheDocument();
});

test("a conversation that is summarized says so, and then unfolds to the summary", async () => {
  await openFeed();
  emit("agentActivityChangedEventResponse", { sessionId: "s1", activity: { type: "compacting" } });
  expect(await screen.findByText("Summarizing the conversation…")).toBeInTheDocument();

  emit("messageAddedEventResponse", {
    message: reply("a1", { type: "compaction", summary: "The helper is renamed." }),
  });
  const note = await screen.findByRole("button", { name: "Earlier conversation summarized" });
  await userEvent.click(note);

  expect(await screen.findByText("The helper is renamed.")).toBeInTheDocument();
  expect(screen.queryByText("Summarizing the conversation…")).not.toBeInTheDocument();
});
