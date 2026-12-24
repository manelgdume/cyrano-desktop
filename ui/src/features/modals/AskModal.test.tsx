import { act, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { pickOne, promptText, type ChoiceQuestion, type TextQuestion } from "@/stores/ask";
import { renderShell } from "@/test/renderShell";

const askText = async (question: Partial<TextQuestion> = {}) => {
  renderShell();
  let answer!: ReturnType<typeof promptText>;
  act(() => void (answer = promptText({ title: "Create branch", action: "Create", ...question })));
  return { answer, dialog: await screen.findByRole("dialog", { name: "Create branch" }) };
};

const askChoice = async (question: Partial<ChoiceQuestion> = {}) => {
  renderShell();
  const asked: ChoiceQuestion = {
    title: "Checkout to",
    placeholder: "Search",
    empty: "There is nothing.",
    choices: [
      { value: "main", label: "main" },
      { value: "dev", label: "develop", disabled: true },
      { value: "fix", label: "fix/dev" },
    ],
    ...question,
  };
  let answer!: ReturnType<typeof pickOne>;
  act(() => void (answer = pickOne(asked)));
  return { answer, dialog: await screen.findByRole("dialog", { name: "Checkout to" }) };
};

test("a text is answered without the space around it", async () => {
  const { answer } = await askText({ value: "old" });

  // What was there is selected: typing takes its place.
  await userEvent.keyboard(" fix/login {Enter}");

  expect(await answer).toBe("fix/login");
});

test("a text that is needed can't be left blank", async () => {
  const { answer, dialog } = await askText();

  await userEvent.keyboard("  {Enter}");
  expect(within(dialog).getByRole("button", { name: "Create" })).toBeDisabled();
  await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));

  expect(await answer).toBeNull();
});

test("an optional text can be left blank", async () => {
  const { answer } = await askText({ optional: true });

  await userEvent.keyboard("{Enter}");

  expect(await answer).toBe("");
});

test("a choice is searched by its label and picked with Enter", async () => {
  const { answer } = await askChoice();

  await userEvent.keyboard("FIX{Enter}");

  expect(await answer).toEqual({ value: "fix", created: false });
});

test("a choice that is disabled can't be picked", async () => {
  const { answer, dialog } = await askChoice();

  await userEvent.keyboard("develop{Enter}");
  expect(dialog).toBeInTheDocument();
  await userEvent.keyboard("{Escape}");

  expect(await answer).toBeNull();
});

test("what was typed can be created when no choice is called that", async () => {
  const { answer, dialog } = await askChoice({ create: (typed) => `Create “${typed}”` });
  await userEvent.keyboard("main");
  expect(within(dialog).queryByRole("option", { name: /Create/ })).not.toBeInTheDocument();

  await userEvent.keyboard("tenance");
  await userEvent.click(await within(dialog).findByRole("option", { name: "Create “maintenance”" }));

  expect(await answer).toEqual({ value: "maintenance", created: true });
});

test("choices that can't be loaded say why", async () => {
  const { dialog } = await askChoice({ choices: Promise.reject(new Error("Not a git repository")) });

  expect(await within(dialog).findByRole("alert")).toHaveTextContent("Not a git repository");
});
