import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { localModel } from "@/test/fakeBackend";
import { openSettings } from "@/test/openSettings";

async function openModels() {
  openSettings("models");
  const list = await screen.findByRole("list", { name: "Models" });
  await waitFor(() => expect(list).toHaveTextContent("Opus 5.5"));
  return list;
}

test("every model is listed with its context, and the default one is marked", async () => {
  backend.models.push(localModel("qwen3"));

  const list = await openModels();

  expect(list).not.toHaveTextContent("claude-opus-5-5");
  expect(list).toHaveTextContent("Default");
  expect(list).toHaveTextContent("1M");
  expect(list).toHaveTextContent("qwen3");
});

test("models are searched, also by the name of their provider", async () => {
  backend.models.push(localModel("qwen3"));
  const list = await openModels();

  await userEvent.type(screen.getByLabelText("Search models"), "ollama");
  expect(list).toHaveTextContent("qwen3");
  expect(list).not.toHaveTextContent("Opus 5.5");
  await userEvent.type(screen.getByLabelText("Search models"), "zzz");

  expect(list).toHaveTextContent("No model matches “ollamazzz”.");
});

test("a model is hidden from the picker, and shown again", async () => {
  backend.models.push(localModel("qwen3"));
  await openModels();
  const toggle = screen.getByRole("switch", { name: "Show qwen3 in the model picker" });

  await userEvent.click(toggle);
  expect(await screen.findByText("1 of 2 in the picker")).toBeInTheDocument();
  await userEvent.click(toggle);

  await waitFor(() =>
    expect(sent("updateSettingsCommand")).toEqual([
      { patch: { hiddenModels: ["ollama/qwen3"] } },
      { patch: { hiddenModels: [] } },
    ]),
  );
});

test("a provider with many models shows the first ones until asked for all", async () => {
  backend.models.push(...Array.from({ length: 25 }, (_, index) => localModel(`model-${index}`)));
  const list = await openModels();
  const shown = () => within(list).getAllByRole("switch", { name: /model-/ });
  expect(shown()).toHaveLength(20);

  await userEvent.click(screen.getByRole("button", { name: "Show all 25" }));

  expect(shown()).toHaveLength(25);
});

test("refreshing asks every provider again", async () => {
  const list = await openModels();
  backend.models.push(localModel("new-one"));

  await userEvent.click(screen.getByRole("button", { name: "Refresh models" }));

  await waitFor(() => expect(list).toHaveTextContent("new-one"));
  expect(sent("listModelsCommand")).toContainEqual({ all: true, refresh: true });
});
