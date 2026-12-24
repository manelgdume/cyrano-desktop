import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { localModel, opus, session } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { renderShell } from "@/test/renderShell";
import { ModelMenu } from "./ModelMenu";

const models = [opus, localModel("gemma4:26b"), localModel("qwen3:8b")];
const names = (menu: HTMLElement) =>
  within(menu)
    .getAllByRole("menuitem")
    .map((item) => item.textContent);

async function openMenu() {
  await userEvent.click(await screen.findByRole("button", { name: /^Model:/ }));
  return screen.findByRole("menu", { name: "Model" });
}

test("the model picker filters models by text, and Enter picks the first", async () => {
  renderShell({ models });
  const menu = await openMenu();
  expect(names(menu)).toHaveLength(4);

  await userEvent.type(within(menu).getByLabelText("Search models"), "qwen");
  expect(names(menu)).toEqual(["qwen3:8b", "Manage providers…"]);
  await userEvent.keyboard("{Enter}");

  expect(await screen.findByRole("button", { name: /^Model: qwen3:8b/ })).toBeInTheDocument();
});

test("the model picker says when no model matches", async () => {
  renderShell({ models });
  const menu = await openMenu();

  await userEvent.type(within(menu).getByLabelText("Search models"), "nothing here");

  expect(within(menu).getByText(/No models match/)).toBeInTheDocument();
});

test("every word searched has to be in the model's name or provider", async () => {
  render(<ModelMenu open onClose={vi.fn()} models={models} current={null} onPick={vi.fn()} />);
  const search = screen.getByLabelText("Search models");

  await userEvent.type(search, "8b OLLAMA");
  expect(names(screen.getByRole("menu"))).toEqual(["qwen3:8b"]);
  await userEvent.clear(search);
  await userEvent.type(search, "ollama");

  expect(names(screen.getByRole("menu"))).toEqual(["gemma4:26b", "qwen3:8b"]);
});

test("tuning another model switches to it first, and keeps the menu open", async () => {
  const asked: unknown[] = [];
  const options = {
    values: { effort: null, defaultEffort: "high", compactAt: null } as const,
    onEffort: (effort: unknown) => asked.push({ effort }),
    onCompact: (compactAt: unknown) => asked.push({ compactAt }),
  };
  const tunable = localModel("qwen3:8b", { efforts: ["low", "high"] });
  renderWithQuery(
    <ModelMenu
      open
      onClose={vi.fn()}
      models={[opus, tunable]}
      current={opus.key}
      onPick={(...picked) => asked.push(picked)}
      options={options}
    />,
  );

  await userEvent.click(screen.getByRole("button", { name: "Options for qwen3:8b" }));
  const panel = await screen.findByRole("group", { name: "qwen3:8b options" });
  await userEvent.click(within(panel).getByRole("button", { name: "Low" }));

  expect(asked).toEqual([["ollama/qwen3:8b", { keepOpen: true }], { effort: "low" }]);
});

test("a model without anything to tune has no options nor summary", async () => {
  renderShell({ models, sessions: [session({ id: "s1", model: opus.key })] }, "s1");
  const menu = await openMenu();
  expect(within(menu).queryByRole("button", { name: "Options for gemma4:26b" })).not.toBeInTheDocument();

  await userEvent.click(within(menu).getByRole("menuitem", { name: /gemma4:26b/ }));

  await waitFor(() => expect(screen.getByRole("button", { name: "Model: gemma4:26b" })).toBeInTheDocument());
});
