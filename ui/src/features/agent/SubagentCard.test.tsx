import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ToolCall } from "@/ipc/api";
import { sent, startBackend } from "@/test/backend";
import { history, message, toolCall, toolUse } from "@/test/fakeBackend";
import { emit, renderWithQuery } from "@/test/render";
import { SubagentCard } from "./SubagentCard";

const subagent = (fields: Partial<ToolCall> = {}) =>
  toolCall({
    id: "c1",
    name: "spawn_agent",
    kind: "agent",
    input: { title: "Find uses", task: "Find who calls it.", access: "read" },
    output: "Two callers.",
    ...fields,
  });

/** What the subagent of the call `c1` did: it read a file and answered. */
const work = () => {
  const said = (id: string, block: ReturnType<typeof toolUse> | { type: "text"; text: string }) =>
    message({ id, sessionId: "c1", role: "assistant", blocks: [block] });
  const read = toolCall({
    id: "t1",
    sessionId: "c1",
    name: "read_file",
    kind: "read",
    input: { path: "a.ts" },
  });
  return history(
    [
      message({ id: "u1", sessionId: "c1", blocks: [{ type: "text", text: "Find who calls it." }] }),
      said("a1", toolUse("t1", "read_file", { path: "a.ts" })),
      said("a2", { type: "text", text: "Two callers." }),
    ],
    [read],
  );
};

test("a subagent that is done unfolds to what it did, and only then asks for it", async () => {
  startBackend({ histories: { c1: work() } });
  renderWithQuery(<SubagentCard call={subagent({ meta: { tokens: 12_000, edited: false } })} />);
  const line = screen.getByRole("button", { name: /Subagent Find uses/ });
  expect(line).toHaveTextContent("12K tokens");
  expect(sent("getSessionHistoryCommand")).toEqual([]);

  await userEvent.click(line);

  expect(await screen.findByText("Two callers.")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /Read a\.ts/ })).toBeInTheDocument();
  expect(sent("getSessionHistoryCommand")).toEqual([{ sessionId: "c1" }]);
});

test("while it works its line says what it is doing", async () => {
  startBackend({ histories: { c1: history([], []) } });
  renderWithQuery(<SubagentCard call={subagent({ status: "running", output: null })} />);
  const line = screen.getByRole("button", { name: /Subagent Find uses/ });
  expect(within(line).getByLabelText("Running")).toBeInTheDocument();
  await screen.findByRole("button", { name: /Subagent/ });

  const call = toolCall({
    id: "t2",
    sessionId: "c1",
    name: "grep",
    kind: "search",
    input: { pattern: "run" },
  });
  emit("toolCallUpdatedEventResponse", { call: { ...call, status: "running" } });

  expect(await within(line).findByText('"run"')).toBeInTheDocument();
});

test.each<[string, Partial<ToolCall>, ReturnType<typeof history>]>([
  ["in a fork, which has not what it did", {}, history([], [])],
  ["when it did not finish", { status: "error", output: "The subagent did not finish: no key" }, work()],
])("its result shows %s", async (_when, fields, did) => {
  startBackend({ histories: { c1: did } });
  const call = subagent(fields);
  renderWithQuery(<SubagentCard call={call} />);

  await userEvent.click(screen.getByRole("button", { name: /Subagent/ }));

  expect(await screen.findByText(call.output!)).toBeInTheDocument();
});
