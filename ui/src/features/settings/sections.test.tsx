import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { localModel } from "@/test/fakeBackend";
import { openSettings } from "@/test/openSettings";

test("the profile's name is saved without the space around it", async () => {
  openSettings("profile");

  await userEvent.type(await screen.findByLabelText("Name"), "  Ada {Enter}");

  expect(await screen.findByText("A")).toBeInTheDocument();
  expect(sent("updateSettingsCommand")).toEqual([{ patch: { profileName: { type: "set", value: "Ada" } } }]);
});

test("a blank name takes it away", async () => {
  backend.settings.profileName = "Ada";
  openSettings("profile");

  await userEvent.clear(await screen.findByLabelText("Name"));
  await userEvent.keyboard("{Enter}");

  await waitFor(() => expect(backend.settings.profileName).toBeNull());
  expect(sent("updateSettingsCommand")).toEqual([{ patch: { profileName: { type: "reset" } } }]);
});

test("a name left as it was is not saved", async () => {
  backend.settings.profileName = "Ada";
  openSettings("profile");

  await userEvent.type(await screen.findByLabelText("Name"), " {Enter}");

  expect(screen.getByLabelText("Name")).not.toHaveFocus();
  expect(sent("updateSettingsCommand")).toEqual([]);
});

test("the theme is saved", async () => {
  openSettings("profile");

  await userEvent.click(await screen.findByRole("button", { name: "Light" }));

  await waitFor(() => expect(sent("updateSettingsCommand")).toEqual([{ patch: { theme: "light" } }]));
  expect(screen.getByRole("button", { name: "Light" })).toHaveAttribute("aria-pressed", "true");
});

test("one agent more can work in parallel", async () => {
  openSettings("agents");

  await userEvent.click(await screen.findByRole("button", { name: "More agents" }));

  await waitFor(() => expect(sent("updateSettingsCommand")).toEqual([{ patch: { maxParallelAgents: 5 } }]));
  expect(screen.getByLabelText("Parallel agents")).toHaveTextContent("5");
});

test.each([
  [1, "Fewer agents"],
  [16, "More agents"],
])("with %i agents in parallel there can't be %s", async (count, button) => {
  backend.settings.maxParallelAgents = count;

  openSettings("agents");

  expect(await screen.findByRole("button", { name: button })).toBeDisabled();
});

test("agents can share the project folder", async () => {
  openSettings("agents");

  await userEvent.click(await screen.findByRole("switch", { name: "One worktree per agent" }));

  await waitFor(() =>
    expect(sent("updateSettingsCommand")).toEqual([{ patch: { worktreePerAgent: false } }]),
  );
});

test("the reasoning effort is one for every new agent", async () => {
  openSettings("agents");

  await userEvent.click(await screen.findByRole("button", { name: "Max" }));

  await waitFor(() => expect(sent("updateSettingsCommand")).toEqual([{ patch: { effort: "max" } }]));
});

test("the default model is searched and picked from the keyboard", async () => {
  backend.models.push(localModel("qwen3"));
  openSettings("agents");
  await userEvent.click(await screen.findByRole("button", { name: "Default model: Opus 5.5" }));
  const menu = await screen.findByRole("menu", { name: "Model" });

  await userEvent.type(within(menu).getByLabelText("Search models"), "qwen");
  expect(
    within(menu)
      .getAllByRole("menuitem")
      .map((item) => item.textContent),
  ).toEqual(["qwen3"]);
  await userEvent.keyboard("{Enter}");

  expect(await screen.findByRole("button", { name: "Default model: qwen3" })).toBeInTheDocument();
  expect(sent("updateSettingsCommand")).toEqual([
    { patch: { defaultModel: { type: "set", value: "ollama/qwen3" } } },
  ]);
});

test("without models there is no default to pick", async () => {
  backend.models = [];

  openSettings("agents");

  expect(await screen.findByText("Connect a provider first")).toBeInTheDocument();
});
