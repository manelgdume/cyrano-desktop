import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { plugin } from "@/test/fakeBackend";
import { HookFields } from "./HookFields";
import { EMPTY_DRAFT, type PluginDraft } from "./pluginSpec";

const github = plugin({ id: "g", name: "GitHub", toolPattern: "mcp__github__*" });

/** The fields, and how to read what they say so far. */
function showFields() {
  let written: PluginDraft = EMPTY_DRAFT;
  function Form() {
    const [draft, setDraft] = useState(EMPTY_DRAFT);
    written = draft;
    const change = (part: Partial<PluginDraft>) => setDraft({ ...draft, ...part });
    return <HookFields draft={draft} plugins={[github]} onChange={change} />;
  }
  render(<Form />);
  return () => written;
}

/** Opens the list of tools, and checks or unchecks one. */
async function openTools() {
  await userEvent.click(screen.getByRole("button", { name: /^For which tools/ }));
  const list = within(screen.getByRole("dialog", { name: "For which tools" }));
  const box = (name: string) => list.getByRole("checkbox", { name });
  return { box, press: (name: string) => userEvent.click(box(name)) };
}

test("a hook can be for several tools, or for any again", async () => {
  const read = showFields();
  const { box, press } = await openTools();
  expect(box("Any tool")).toBeChecked();

  await press("Search");
  await press("Run commands");
  expect(read().tools).toEqual(["glob", "grep", "bash"]);
  expect(box("Any tool")).not.toBeChecked();
  expect(screen.getByRole("button", { name: "For which tools: Search, Run commands" })).toBeInTheDocument();
  await press("Search");
  expect(read().tools).toEqual(["bash"]);
  await press("Any tool");

  expect(read().tools).toEqual([]);
});

test("a hook can be for one server, and for any it is for each of them", async () => {
  const read = showFields();
  const { box, press } = await openTools();

  await press("GitHub");
  expect(read().tools).toEqual(["mcp__github__*"]);
  await press("Any MCP server");

  expect(read().tools).toEqual(["mcp__*"]);
  expect(box("GitHub")).toBeChecked();
  expect(box("GitHub")).toBeDisabled();
});

test("what narrows the calls depends on the tools", async () => {
  const read = showFields();
  expect(screen.getByLabelText("Only if the command or the file has (optional)")).toBeInTheDocument();
  const { press } = await openTools();

  await press("Run commands");
  await userEvent.type(screen.getByLabelText("Only if the command has (optional)"), "git push");
  expect(read().pattern).toBe("git push");
  await press("Run commands");
  await press("Edit files");
  expect(screen.getByLabelText("Only if the file has (optional)")).toBeInTheDocument();
  await press("Edit files");
  await press("GitHub");

  expect(screen.queryByLabelText(/^Only if/)).not.toBeInTheDocument();
});

test("a moment that is not about a tool does not ask for which", async () => {
  const read = showFields();

  await userEvent.selectOptions(screen.getByLabelText("When"), "When an agent finishes");

  expect(read().event).toBe("run_ended");
  expect(screen.queryByRole("button", { name: /^For which tools/ })).not.toBeInTheDocument();
  expect(screen.queryByLabelText(/^Only if/)).not.toBeInTheDocument();
  expect(screen.getByText(/CYRANO_RUN_END/)).toBeInTheDocument();
});
