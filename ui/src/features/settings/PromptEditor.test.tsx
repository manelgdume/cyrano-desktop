import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { openSettings } from "@/test/openSettings";

/** The prompt of the agent mode, in the settings. */
async function openPrompt() {
  openSettings("agents");
  return screen.findByLabelText<HTMLTextAreaElement>("System prompt");
}

test("the prompt saves as you type, with the focus still in it", async () => {
  const editor = await openPrompt();
  expect(screen.queryByRole("button", { name: /Save/ })).not.toBeInTheDocument();

  await userEvent.clear(editor);
  await userEvent.type(editor, "Be brief");

  await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("Saved"));
  expect(sent("updateSettingsCommand")).toEqual([
    { patch: { agentModes: { agent: { prompt: "Be brief" } } } },
  ]);
  expect(editor).toHaveFocus();
});

test("Ctrl+S saves without waiting", async () => {
  const editor = await openPrompt();

  await userEvent.type(editor, "!{Control>}s{/Control}");

  expect(sent("updateSettingsCommand")).toHaveLength(1);
});

test("an empty prompt is not saved, and says so", async () => {
  const editor = await openPrompt();

  await userEvent.clear(editor);
  await userEvent.type(editor, " {Control>}s{/Control}");

  expect(await screen.findByText("An empty prompt is not saved.")).toBeInTheDocument();
  expect(sent("updateSettingsCommand")).toEqual([]);
});

test("a variable is written where the cursor is", async () => {
  const editor = await openPrompt();
  await userEvent.clear(editor);
  await userEvent.type(editor, "In , be brief");
  editor.setSelectionRange(3, 3);

  await userEvent.click(screen.getByRole("button", { name: /Variables/ }));
  await userEvent.click(screen.getByRole("menuitem", { name: /\{\{project\}\}/ }));

  expect(screen.queryByRole("menu", { name: "Variables" })).not.toBeInTheDocument();
  expect(editor).toHaveValue("In {{project}}, be brief");
  await waitFor(() => expect(editor).toHaveFocus());
});

test("Escape closes the variables and not the settings", async () => {
  const editor = await openPrompt();
  await userEvent.click(screen.getByRole("button", { name: /Variables/ }));

  await userEvent.keyboard("{Escape}");

  expect(screen.queryByRole("menu", { name: "Variables" })).not.toBeInTheDocument();
  expect(editor).toBeInTheDocument();
});

test("a name between braces that is no variable is pointed out", async () => {
  const editor = await openPrompt();

  await userEvent.type(editor, " {{{{branch}} {{{{nope}}");

  expect(screen.getByText(/Not a variable/)).toHaveTextContent(/: \{\{nope\}\}$/);
});

test("the prompt can go back to the default", async () => {
  backend.settings.agentModes = { ...backend.settings.agentModes, agent: { prompt: "Be brief" } };
  const editor = await openPrompt();
  expect(editor).toHaveValue("Be brief");

  await userEvent.click(screen.getByRole("button", { name: /Reset to default/ }));

  await waitFor(() =>
    expect(sent("updateSettingsCommand")).toEqual([{ patch: { agentModes: { agent: { prompt: null } } } }]),
  );
  expect(editor).toHaveValue("You are Cyrano in {{project}}.\n\n## Mode: agent");
});
