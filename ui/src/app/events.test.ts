import { QueryClient, type QueryKey } from "@tanstack/react-query";
import type { BackendEvent, BackendEventName, BackendEventPayload, PermissionRequest } from "@/ipc/api";
import { useLive } from "@/stores/live";
import { subscribeOutput } from "@/stores/terminalOutput";
import { history, lastRun, prompt, reply, session, terminal, toolCall, toStored } from "@/test/fakeBackend";
import { applyEvent } from "./events";
import { keys } from "./queries/keys";

const request = { id: "r1", sessionId: "s1" } as PermissionRequest;
const changes = keys.changes({ projectId: "p1", sessionId: "s1" });

/** A cache with the session `s1` and its conversation, and how to send it an event. */
function openCache() {
  const client = new QueryClient();
  client.setQueryData(keys.sessions, [session({ id: "s1", status: "running" })]);
  client.setQueryData(keys.terminals, [terminal({ id: "t-events" })]);
  client.setQueryData(keys.history("s1"), history([prompt("u1", "Hi")]));
  for (const key of [keys.inbox, changes, keys.gitOutput, keys.plugins]) client.setQueryData(key, []);
  return {
    read: (key: QueryKey) => client.getQueryData(key),
    isStale: (key: QueryKey) => client.getQueryState(key)!.isInvalidated,
    emit: <Name extends BackendEventName>(name: Name, payload: BackendEventPayload<Name>) =>
      applyEvent(client, { name, payload } as BackendEvent),
  };
}

test("a session that changed takes its place in the list with its run as it was, and the inbox is asked for again", () => {
  const { emit, read, isStale } = openCache();
  const renamed = session({ id: "s1", status: "running", title: "Fix login" });

  emit("sessionUpdatedEventResponse", { session: toStored(renamed) });

  expect(read(keys.sessions)).toEqual([renamed]);
  expect(isStale(keys.inbox)).toBe(true);
  expect(isStale(changes)).toBe(false);
});

test("an archived session leaves the list", () => {
  const { emit, read } = openCache();

  emit("sessionUpdatedEventResponse", { session: toStored(session({ id: "s1", archived: true })) });

  expect(read(keys.sessions)).toEqual([]);
});

test("git is read again once a session gets its worktree", () => {
  const { emit, isStale } = openCache();

  emit("sessionUpdatedEventResponse", { session: toStored(session({ id: "s1", worktreePath: "/wt/s1" })) });

  expect(isStale(changes)).toBe(true);
});

test("a run that ended shows in its session, which loses what it was writing", () => {
  const { emit, read, isStale } = openCache();
  const failed = session({ id: "s1", status: "stopped", end: { type: "failed", message: "No key" } });
  emit("assistantDeltaEventResponse", { sessionId: "s1", kind: "text", text: "Half" });

  emit("agentRunUpdatedEventResponse", { run: lastRun(failed) });

  expect(read(keys.sessions)).toEqual([failed]);
  expect(useLive.getState().streams).toEqual({});
  expect(isStale(keys.inbox)).toBe(true);
});

test("a run that goes on keeps what it is writing", () => {
  const { emit, read } = openCache();
  emit("assistantDeltaEventResponse", { sessionId: "s1", kind: "text", text: "Half" });

  emit("agentRunUpdatedEventResponse", {
    run: lastRun(session({ id: "s1", status: "running", contextTokens: 900 })),
  });

  expect(read(keys.sessions)).toMatchObject([{ status: "running", contextTokens: 900 }]);
  expect(useLive.getState().streams).toHaveProperty("s1");
});

test("a run of a session that is not listed changes nothing", () => {
  const { emit, read } = openCache();
  const before = read(keys.sessions);

  emit("agentRunUpdatedEventResponse", { run: lastRun(session({ id: "gone", status: "running" })) });

  expect(read(keys.sessions)).toEqual(before);
});

test("a message is added once, and the agent's takes the place of what it was writing", () => {
  const { emit, read } = openCache();
  emit("assistantDeltaEventResponse", { sessionId: "s1", kind: "text", text: "Hel" });

  emit("messageAddedEventResponse", { message: prompt("u1", "Hi") });
  expect(useLive.getState().streams).toHaveProperty("s1");
  emit("messageAddedEventResponse", { message: reply("a1", "Hello") });

  expect(read(keys.history("s1"))).toEqual(history([prompt("u1", "Hi"), reply("a1", "Hello")]));
  expect(useLive.getState().streams).toEqual({});
});

test("a tool call is updated in its place", () => {
  const { emit, read } = openCache();
  const call = toolCall({ id: "t1", name: "bash", kind: "bash", status: "running" });

  emit("toolCallUpdatedEventResponse", { call });
  emit("toolCallUpdatedEventResponse", { call: { ...call, status: "done" } });

  expect(read(keys.history("s1"))).toMatchObject({ toolCalls: [{ id: "t1", status: "done" }] });
});

test("a permission waits until it is resolved", () => {
  const { emit, read } = openCache();

  emit("permissionRequestedEventResponse", { request });
  expect(read(keys.history("s1"))).toMatchObject({ pending: [request] });
  emit("permissionResolvedEventResponse", { sessionId: "s1", requestId: "r1" });

  expect(read(keys.history("s1"))).toMatchObject({ pending: [] });
});

test("changes in a project's files, and in the plugins, ask for them again", () => {
  const { emit, isStale } = openCache();

  emit("changesUpdatedEventResponse", {
    projectId: "p1",
  } as BackendEventPayload<"changesUpdatedEventResponse">);
  expect(isStale(changes)).toBe(true);
  expect(isStale(keys.gitOutput)).toBe(true);
  expect(isStale(keys.plugins)).toBe(false);
  emit("pluginsUpdatedEventResponse", null);

  expect(isStale(keys.plugins)).toBe(true);
});

test("a terminal's output is kept for its view, and so is how it ended", () => {
  const { emit, read } = openCache();
  const heard: string[] = [];

  emit("terminalOutputEventResponse", { terminalId: "t-events", data: "$ ls" });
  subscribeOutput("t-events", (data) => heard.push(data))();
  emit("terminalExitedEventResponse", { terminalId: "t-events", code: 1 });

  expect(heard).toEqual(["$ ls"]);
  expect(useLive.getState().exited).toEqual({ "t-events": 1 });
  expect(read(keys.terminals)).toMatchObject([{ id: "t-events", isOpen: false }]);
});
