import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend } from "@/test/backend";
import { openSettings } from "@/test/openSettings";

const defaultPrompt = (mode: string) => `You are Cyrano in {{project}}.\n\n## Mode: ${mode}`;

async function openModes() {
  openSettings("agents");
  return screen.findByLabelText("System prompt");
}

test("a mode shows its prompt and its tools, plugins included, which can't be turned off", async () => {
  const editor = await openModes();

  expect(editor).toHaveValue(defaultPrompt("agent"));
  expect(screen.getByText("edit_file")).toBeInTheDocument();
  const tools = screen.getByRole("list", { name: "Tools" });
  expect(tools).toHaveTextContent("GitHub");
  expect(tools).toHaveTextContent("list_issues");
  expect(screen.queryByRole("switch", { name: "edit_file" })).not.toBeInTheDocument();
});

test("each mode has its own prompt and tools", async () => {
  await openModes();

  await userEvent.click(screen.getByRole("button", { name: "Plan" }));

  await waitFor(() => expect(screen.getByLabelText("System prompt")).toHaveValue(defaultPrompt("plan")));
  expect(screen.queryByText("edit_file")).not.toBeInTheDocument();
});

test("a tool unfolds to what it takes", async () => {
  await openModes();

  await userEvent.click(screen.getByText("read_file"));

  expect(await screen.findByText("path")).toBeInTheDocument();
});

test("an unsaved prompt is saved in its mode when switching to another", async () => {
  const editor = await openModes();

  await userEvent.type(editor, " Be brief.");
  await userEvent.click(screen.getByRole("button", { name: "Plan" }));

  await waitFor(() =>
    expect(backend.settings.agentModes).toEqual({
      ask: { prompt: null },
      agent: { prompt: `${defaultPrompt("agent")} Be brief.` },
      plan: { prompt: null },
    }),
  );
});
