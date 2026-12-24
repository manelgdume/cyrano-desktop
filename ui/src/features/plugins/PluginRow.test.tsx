import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import type { Plugin } from "@/ipc/api";
import { plugin } from "@/test/fakeBackend";
import { PluginRow } from "./PluginRow";
import type { PluginActions } from "./usePlugins";

const server = { connected: true, error: null, tools: [] };

function showRow(fields: Partial<Plugin>, plugins: Plugin[] = []) {
  const toggle = vi.fn();
  const actions = { toggle } as unknown as PluginActions;
  render(
    <PluginRow plugin={plugin({ id: "g", name: "GitHub", ...fields })} plugins={plugins} actions={actions} />,
  );
  return toggle;
}

test.each<[string, Partial<Plugin>]>([
  ["Off", { enabled: false }],
  ["On", { spec: { kind: "skill", content: "", applies: "always", files: [] } }],
  ["Starts when an agent runs", {}],
  ["1 tool", { server: { ...server, tools: ["a"] } }],
  ["2 tools", { server: { ...server, tools: ["a", "b"] } }],
  ["Error", { server: { ...server, connected: false, error: "exited with 1" } }],
])("a plugin says it is “%s”", (expected, fields) => {
  showRow(fields);

  expect(screen.getByText(expected)).toBeInTheDocument();
});

test("a server that failed says why instead of what it is for", () => {
  showRow({ description: "Issues", server: { ...server, error: "exited with 1" } });

  expect(screen.getByText("exited with 1")).toBeInTheDocument();
  expect(screen.queryByText("Issues")).not.toBeInTheDocument();
});

test("a hook says when it runs and what for", () => {
  const command = "node check.js";
  const tools = ["bash", "glob", "grep", "mcp__github__*"];
  const spec = { kind: "hook", event: "pre_tool_use", tools, pattern: "git push", command } as const;
  showRow({ spec }, [plugin({ id: "gh", name: "My GitHub", toolPattern: "mcp__github__*" })]);

  expect(
    screen.getByText("Before a tool runs · Search, Run commands, My GitHub · git push"),
  ).toBeInTheDocument();
});

test("a plugin is turned off for good, and only a server that is on can be restarted", async () => {
  const toggle = showRow({ spec: { kind: "skill", content: "", applies: "always", files: [] } });
  expect(screen.queryByRole("button", { name: "Restart GitHub" })).not.toBeInTheDocument();

  await userEvent.click(screen.getByRole("switch", { name: "GitHub enabled" }));

  expect(toggle.mock.calls).toEqual([["g", false]]);
});

test.each([
  ["In every prompt", "always", []],
  ["Read when it is needed · 1 file", "when_relevant", ["run.py"]],
  ["Read when it is needed · 2 files", "when_relevant", ["run.py", "forms.md"]],
] as const)("a skill says “%s”", (expected, applies, files) => {
  showRow({ spec: { kind: "skill", content: "", applies, files: [...files] } });

  expect(screen.getByText(expected)).toBeInTheDocument();
});

test("only a skill that came from somewhere can be brought up to date", () => {
  const spec = { kind: "skill", content: "", applies: "always", files: [] } as const;
  showRow({ spec: { ...spec, files: [] }, source: "skill-tests-first" });
  expect(screen.queryByRole("button", { name: "Update GitHub" })).not.toBeInTheDocument();

  showRow({ spec: { ...spec, files: [] }, source: "https://github.com/acme/skills#pdf" });

  expect(screen.getByRole("button", { name: "Update GitHub" })).toBeInTheDocument();
});
