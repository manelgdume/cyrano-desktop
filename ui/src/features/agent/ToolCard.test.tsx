import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ToolCall } from "@/ipc/api";
import { history, prompt, reply, session, toolCall, toolUse } from "@/test/fakeBackend";
import { startBackend } from "@/test/backend";
import { emit, renderWithQuery } from "@/test/render";
import { renderShell } from "@/test/renderShell";
import { setLanguage } from "@/app/i18n";
import { describe as describeCall, summarize, ToolCard, ToolGroup } from "./ToolCard";

const read = toolCall({
  id: "t1",
  name: "read_file",
  kind: "read",
  meta: { path: "src/app.ts", lines: 184 },
});
const search = toolCall({
  id: "t2",
  name: "grep",
  kind: "search",
  meta: { pattern: "auth", matches: 9, files: 3 },
});
const list = toolCall({ id: "t3", name: "list_dir", kind: "list", meta: { path: "src/auth", entries: 4 } });
const listing: ToolCall = { ...list, status: "running", meta: {}, input: { path: "src/auth" } };

/** A running session whose agent read, searched and listed, with the records of `calls`. */
function openExploration(calls: ToolCall[]) {
  const uses = [toolUse("t1", "read_file"), toolUse("t2", "grep"), toolUse("t3", "list_dir")];
  renderShell(
    {
      sessions: [session({ id: "s1", title: "Explore", status: "running" })],
      histories: { s1: history([prompt("u1", "Where is auth?"), reply("a1", ...uses)], calls) },
    },
    "s1",
  );
  return screen.findByRole("button", { name: /Exploring/ });
}

test("while calls run their line counts them, and names only one that takes a while", async () => {
  // Naming each quick call would flicker through every file.
  const line = await openExploration([read, search, listing]);

  expect(line).toHaveTextContent("Read 1 file, 1 search, 1 folder");
  expect(line).not.toHaveTextContent("src/auth");

  await waitFor(() => expect(line).toHaveTextContent("Listed src/auth"), { timeout: 2000 });
});

test("reads and searches in a row fold into one line that expands", async () => {
  const line = await openExploration([read, search, listing]);
  expect(line).toHaveAttribute("aria-expanded", "false");
  expect(screen.queryByText("184 lines")).not.toBeInTheDocument();

  emit("toolCallUpdatedEventResponse", { call: list });
  const done = await screen.findByRole("button", { name: /Explored/ });
  expect(done).toHaveTextContent("Read 1 file, 1 search, 1 folder");
  await userEvent.click(done);

  expect(done).toHaveAttribute("aria-expanded", "true");
  expect(await screen.findByText("184 lines")).toBeInTheDocument();
  expect(screen.getByText("9 in 3 files")).toBeInTheDocument();
});

test("a group of calls stays in place, and open, when the calls' records land", async () => {
  // The reply is stored before its calls are.
  const line = await openExploration([]);
  await userEvent.click(line);
  expect(line).toHaveAttribute("aria-expanded", "true");

  // Each record has its own id, not the model's tool-use id.
  for (const call of [read, search, list])
    emit("toolCallUpdatedEventResponse", { call: { ...call, id: `record-${call.id}` } });
  const done = await screen.findByRole("button", { name: /Explored/ });

  expect(done).toBe(line);
  expect(done).toHaveAttribute("aria-expanded", "true");
});

test("a group says how many of its calls failed", () => {
  render(<ToolGroup calls={[{ ...read, status: "error" }, search, { ...list, status: "denied" }]} />);

  expect(screen.getByRole("button")).toHaveTextContent("2 failed");
});

test.each<[string, Partial<ToolCall>, boolean]>([
  ["a failed command", { meta: { command: "pnpm test", exit_code: 1 } }, true],
  ["a command that went well", { meta: { command: "pnpm test", exit_code: 0 } }, false],
  ["an edit that failed", { name: "edit_file", kind: "edit", status: "error" }, false],
])("%s starts with its output unfolded: %s", (_what, fields, unfolded) => {
  render(
    <ToolCard call={toolCall({ id: "t1", name: "bash", kind: "bash", output: "the output", ...fields })} />,
  );

  expect(screen.getByRole("button")).toHaveAttribute("aria-expanded", String(unfolded));
  expect(screen.queryAllByText("the output")).toHaveLength(unfolded ? 1 : 0);
});

test.each<[string, string, ToolCall["meta"], string, string | undefined, boolean]>([
  ["read_file", "read", { path: "a.ts", lines: 3 }, "Read a.ts", "3 lines", false],
  ["list_dir", "list", {}, "Listed .", undefined, false],
  ["grep", "search", { pattern: "x", matches: 2, files: 1 }, 'Searched "x"', "2 in 1 file", false],
  ["glob", "search", { pattern: "*.ts", matches: 1 }, "Found *.ts", "1 file", false],
  ["edit_file", "edit", { path: "a.ts", added: 3, removed: 2 }, "Edited a.ts", "+3 −2", true],
  ["write_file", "write", { path: "a.ts", added: 3 }, "Wrote a.ts", "+3", true],
  ["write_file", "write", { path: "a.ts", created: true }, "Created a.ts", undefined, true],
  ["bash", "bash", { command: "ls", exit_code: 2 }, "Ran ls", "exit 2", true],
  ["bash", "bash", { command: "ls", exit_code: 1, timed_out: true }, "Ran ls", "timed out", true],
  [
    "read_command_output",
    "command",
    { command: "pnpm dev" },
    "Read the output of pnpm dev",
    undefined,
    false,
  ],
  ["stop_command", "command", { command: "pnpm dev" }, "Stopped pnpm dev", undefined, false],
  ["update_tasks", "tasks", { tasks: [{ status: "done" }, {}] }, "Updated the tasks ", "1 of 2 done", false],
  ["present_plan", "plan", { plan: "First\nSecond" }, "Planned First", undefined, false],
  ["spawn_agent", "agent", { title: "Look", tokens: 12_000 }, "Subagent Look", "12K tokens", true],
  ["mcp__github__list_issues", "mcp", {}, "Called github · list_issues", undefined, false],
])("a call to %s (%s) with %j reads “%s”, %s", (name, kind, meta, text, stat, standalone) => {
  const described = describeCall(toolCall({ id: "t1", name, kind, meta }));

  expect(`${described.verb} ${described.target}`).toBe(text);
  expect(described.stat).toBe(stat);
  expect(described.standalone).toBe(standalone);
});

test("a run of calls is counted by what they do", () => {
  const plugin = toolCall({ id: "t4", name: "mcp__x__y", kind: "mcp" });

  expect(summarize([read, read, search, search, list, plugin])).toBe(
    "Read 2 files, 2 searches, 1 folder, 1 tool call",
  );
  expect(summarize([search, list, list])).toBe("1 search, 2 folders");
  setLanguage("es");
  expect(summarize([read, read, search, list, list, plugin])).toBe(
    "Leídos 2 archivos, 1 búsqueda, 2 carpetas, 1 llamada a una herramienta",
  );
});

test("a command in the background is started, not run", () => {
  const input = { command: "pnpm dev", background: true };

  const described = describeCall(toolCall({ id: "t1", name: "bash", kind: "bash", input }));

  expect(`${described.verb} ${described.target}`).toBe("Started pnpm dev");
});

test("a picture the agent looked at shows when its line unfolds", async () => {
  const fake = startBackend({});
  fake.files.i1 = "AQI=";
  const image = { id: "i1", name: "login.png", kind: "image", mediaType: "image/png", size: 2 } as const;
  renderWithQuery(<ToolGroup calls={[{ ...read, images: [image] }]} />);

  await userEvent.click(screen.getByRole("button", { name: /Read/ }));

  expect(await screen.findByRole("img", { name: "login.png" })).toHaveAttribute(
    "src",
    "data:image/png;base64,AQI=",
  );
});
