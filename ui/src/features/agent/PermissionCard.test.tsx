import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { PermissionRequest } from "@/ipc/api";
import { sent, startBackend } from "@/test/backend";
import { defaultSettings, history, prompt, reply, session, toolCall, toolUse } from "@/test/fakeBackend";
import { emit, renderWithQuery } from "@/test/render";
import { renderShell } from "@/test/renderShell";
import { PermissionCard } from "./PermissionCard";

const request: PermissionRequest = {
  id: "r1",
  sessionId: "s1",
  subagent: null,
  toolCallId: "t1",
  tool: "bash",
  kind: "bash",
  summary: "pnpm test",
  input: { command: "pnpm test" },
  rulePattern: "pnpm test",
};

test("a command that needs permission shows in the feed until it is resolved", async () => {
  const asked = [prompt("u1", "Test it"), reply("a1", toolUse("t1", "bash", { command: "pnpm test" }))];
  const call = toolCall({ id: "t1", name: "bash", kind: "bash", status: "awaiting_permission" });
  const sessions = [session({ id: "s1", status: "running" })];
  renderShell({ sessions, histories: { s1: history(asked, [call]) } }, "s1");
  await screen.findByText("Test it");

  emit("permissionRequestedEventResponse", { request });
  const card = await screen.findByRole("group", { name: "Permission needed" });
  expect(within(card).getByText("$ pnpm test")).toBeInTheDocument();
  emit("permissionResolvedEventResponse", { sessionId: "s1", requestId: "r1" });

  await waitFor(() => expect(card).not.toBeInTheDocument());
});

test.each([
  ["Allow", "allow"],
  ["Always allow", "always_allow"],
  ["Deny", "deny"],
] as const)("%s answers the request once", async (button, decision) => {
  renderWithQuery(<PermissionCard request={request} />);

  await userEvent.dblClick(screen.getByRole("button", { name: button }));

  await waitFor(() => expect(screen.getByRole("button", { name: button })).toBeDisabled());
  expect(sent("resolvePermissionCommand")).toEqual([{ requestId: "r1", decision }]);
});

test("without an allowlist in use there is no Always allow", async () => {
  startBackend({ settings: { ...defaultSettings, permissionMode: "always_ask" } });

  renderWithQuery(<PermissionCard request={request} />);

  await waitFor(() => expect(screen.queryByRole("button", { name: "Always allow" })).not.toBeInTheDocument());
  expect(screen.getByRole("button", { name: "Allow" })).toBeInTheDocument();
});

test("a request of a subagent says which one asks", () => {
  renderWithQuery(<PermissionCard request={{ ...request, subagent: "Fix tests" }} />);

  expect(screen.getByText("Asked by the subagent “Fix tests”.")).toBeInTheDocument();
});
