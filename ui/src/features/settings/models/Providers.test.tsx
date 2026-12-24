import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend, sent } from "@/test/backend";
import { openSettings } from "@/test/openSettings";

async function openProviders() {
  openSettings("models");
  const list = await screen.findByRole("list", { name: "Providers" });
  await within(list).findByText("Ollama");
  return list;
}

const add = async (name: string) => {
  await userEvent.click(screen.getByRole("button", { name: /Add provider/ }));
  await userEvent.click(screen.getByRole("menuitem", { name }));
};

test("only the providers set up are listed", async () => {
  const providers = await openProviders();

  expect(providers).toHaveTextContent("Ollama");
  expect(providers).not.toHaveTextContent("Anthropic");
});

test("an API key goes to the keychain and is never shown again", async () => {
  const providers = await openProviders();
  await add("Anthropic");

  await userEvent.type(screen.getByLabelText("Anthropic API key"), " sk-ant-secret {Enter}");

  await waitFor(() => expect(providers).toHaveTextContent("Anthropic"));
  expect(sent("saveProviderKeyCommand")).toEqual([{ providerId: "anthropic", key: "sk-ant-secret" }]);
  expect(screen.queryByDisplayValue("sk-ant-secret")).not.toBeInTheDocument();
});

test("a key that works says only that", async () => {
  backend.keys.anthropic = "sk-ant-secret";
  await openProviders();

  await userEvent.click(await screen.findByRole("button", { name: "Test" }));

  expect(await screen.findByLabelText("Works")).toBeInTheDocument();
  expect(screen.queryByText(/ms$/)).not.toBeInTheDocument();
  expect(screen.queryByText("Connected")).not.toBeInTheDocument();
});

test("a key that does not work says why", async () => {
  backend.keys.anthropic = "sk-ant-secret";
  backend.commands.testProviderCommand = async () => {
    throw { kind: "provider", message: "invalid x-api-key" };
  };
  await openProviders();

  await userEvent.click(await screen.findByRole("button", { name: "Test" }));

  expect(await screen.findByLabelText("Failed")).toBeInTheDocument();
  expect(screen.getByText("invalid x-api-key")).toBeInTheDocument();
});

test("a key can be removed", async () => {
  backend.keys.anthropic = "sk-ant-secret";
  const providers = await openProviders();

  await userEvent.click(await screen.findByRole("button", { name: "Remove" }));

  await waitFor(() => expect(providers).not.toHaveTextContent("Anthropic"));
  expect(backend.keys).toEqual({});
});

test("a local server removed can be added again", async () => {
  await openProviders();
  const isOn = () => backend.settings.localServers.find((server) => server.id === "ollama")!.enabled;

  await userEvent.click(screen.getByRole("button", { name: "Remove Ollama" }));
  await waitFor(() => expect(isOn()).toBe(false));
  await waitFor(() =>
    expect(screen.queryByRole("button", { name: "Remove Ollama" })).not.toBeInTheDocument(),
  );
  await add("Ollama");

  await waitFor(() => expect(isOn()).toBe(true));
});

test("an endpoint is added with what is typed, its key only if there is one", async () => {
  const endpoint = { id: "e1", name: "vLLM", baseUrl: "http://gpu:8000/v1" };
  backend.commands.createCustomEndpointCommand = async () => ({
    settings: { ...backend.settings, customEndpoints: [endpoint] },
  });
  const providers = await openProviders();
  await add("OpenAI-compatible endpoint");

  await userEvent.type(screen.getByLabelText("Endpoint name"), "vLLM ");
  await userEvent.type(screen.getByLabelText("Endpoint URL"), "http://gpu:8000/v1{Enter}");

  await waitFor(() => expect(providers).toHaveTextContent("vLLM"));
  expect(sent("createCustomEndpointCommand")).toEqual([
    { name: "vLLM", baseUrl: "http://gpu:8000/v1", apiKey: null },
  ]);
});
