import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { CatalogEntry, Plugin, SuggestedSkill } from "@/ipc/api";
import { useConfirm } from "@/stores/confirm";
import { backend, sent, startBackend } from "@/test/backend";
import { catalogEntry, plugin } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { PluginsPage } from "./PluginsPage";

/** The page, with those plugins installed and those suggested. */
async function openPlugins(plugins: Plugin[], entries: CatalogEntry[] = [], skills: SuggestedSkill[] = []) {
  startBackend({});
  backend.commands.listPluginsCommand = async () => ({ plugins });
  backend.commands.listCatalogCommand = async () => ({ entries, skills });
  renderWithQuery(<PluginsPage />);
  const region = async (name: string) => within(await screen.findByRole("region", { name }));
  return {
    installed: await region("Installed plugins"),
    suggested: await region("Suggested plugins"),
    region,
  };
}

const openTab = (name: string) => userEvent.click(screen.getByRole("button", { name }));

const github = plugin({ id: "g", name: "GitHub", description: "Issues", source: "io.github/github" });
const style = plugin({
  id: "s",
  name: "Style",
  spec: { kind: "skill", content: "Always…", applies: "always", files: [] },
});
const weather = catalogEntry({ id: "acme/weather", name: "Weather", description: "Forecasts" });

test("each tab has its own plugins, narrowed by what they are about", async () => {
  const { installed } = await openPlugins([github, plugin({ id: "l", name: "Linear" }), style]);
  expect(await installed.findByText("GitHub")).toBeInTheDocument();
  expect(installed.queryByText("Style")).not.toBeInTheDocument();

  await userEvent.type(screen.getByLabelText("Search MCP servers"), " ISSUES");
  expect(installed.getByText("GitHub")).toBeInTheDocument();
  expect(installed.queryByText("Linear")).not.toBeInTheDocument();
  await userEvent.clear(screen.getByLabelText("Search MCP servers"));
  await openTab("Skills");

  expect(installed.getByText("Style")).toBeInTheDocument();
  expect(installed.queryByText("GitHub")).not.toBeInTheDocument();
});

test("what is installed is not suggested again, by its origin or its name", async () => {
  const { suggested } = await openPlugins(
    [github],
    [
      catalogEntry({ id: "io.github/github", name: "github-server" }),
      catalogEntry({ id: "acme/github", name: "GITHUB" }),
      weather,
    ],
  );

  expect(await suggested.findByText("Weather")).toBeInTheDocument();
  await waitFor(() => expect(suggested.getAllByRole("button", { name: "Install" })).toHaveLength(1));
});

test("the registry is only asked when something is searched, for what is not suggested already", async () => {
  const { region } = await openPlugins([], [weather]);
  const found = [weather, catalogEntry({ id: "io.bob/weather", name: "weather-pro" })];
  backend.commands.searchRegistryCommand = async () => ({ entries: [...found, ...found], nextCursor: null });
  expect(screen.queryByRole("region", { name: "MCP registry" })).not.toBeInTheDocument();

  await userEvent.type(screen.getByLabelText("Search MCP servers"), "weather");

  const registry = await region("MCP registry");
  expect(await registry.findByText("io.bob/weather")).toBeInTheDocument();
  expect(registry.getAllByRole("button", { name: "Install" })).toHaveLength(1);
  expect(sent("searchRegistryCommand")).toEqual([{ search: "weather", cursor: null }]);
});

test("a plugin is turned off for every session", async () => {
  const { installed } = await openPlugins([github]);
  backend.commands.togglePluginCommand = async () => null;

  await userEvent.click(await installed.findByRole("switch", { name: "GitHub enabled" }));

  await waitFor(() => expect(sent("togglePluginCommand")).toEqual([{ pluginId: "g", enabled: false }]));
});

test("removing a plugin asks first", async () => {
  const { installed } = await openPlugins([github]);
  backend.commands.uninstallPluginCommand = async () => null;

  await userEvent.click(await installed.findByRole("button", { name: "Remove GitHub" }));
  expect(useConfirm.getState().asked?.title).toBe("Remove GitHub?");
  expect(sent("uninstallPluginCommand")).toEqual([]);
  useConfirm.getState().asked!.answer(true);

  await waitFor(() => expect(sent("uninstallPluginCommand")).toEqual([{ pluginId: "g" }]));
});

test("a server of your own is installed with what is typed", async () => {
  const { installed } = await openPlugins([]);
  backend.commands.installPluginCommand = async () => ({ plugin: github });

  await userEvent.click(installed.getByRole("button", { name: "Add your own" }));
  await userEvent.type(installed.getByLabelText("Name"), " Files ");
  await userEvent.type(installed.getByLabelText("Command or URL"), "npx server .{Enter}");

  await waitFor(() => expect(installed.queryByLabelText("Command or URL")).not.toBeInTheDocument());
  const transport = { type: "stdio", command: "npx", args: ["server", "."], env: [], secrets: [] };
  expect(sent("installPluginCommand")).toEqual([
    { name: "Files", description: "", spec: { kind: "mcp", transport }, source: null, secrets: [] },
  ]);
});

test("the form is the one of the tab, without asking what to add", async () => {
  const { installed } = await openPlugins([]);

  await userEvent.click(installed.getByRole("button", { name: "Add your own" }));
  expect(installed.getByLabelText("Command or URL")).toBeInTheDocument();
  await openTab("Skills");
  expect(installed.getByLabelText("Instructions")).toBeInTheDocument();
  await openTab("Hooks");

  expect(installed.getByLabelText("Command to run")).toBeInTheDocument();
  expect(installed.queryByLabelText("Plugin type")).not.toBeInTheDocument();
});

const names = (group: ReturnType<typeof within>) =>
  group.getAllByRole("button", { name: /Install|Set up/ }).length;

test("what is suggested goes by category, each in its own order", async () => {
  const { suggested } = await openPlugins(
    [],
    [
      catalogEntry({ id: "acme/db", name: "Tables", category: "databases" }),
      catalogEntry({ id: "acme/git", name: "Git", category: "code" }),
      catalogEntry({ id: "acme/web", name: "Pages", category: "code" }),
    ],
  );

  await suggested.findByText("Tables");

  const groups = suggested.getAllByRole("group").map((group) => group.getAttribute("aria-label"));
  expect(groups).toEqual(["Development", "Databases"]);
  expect(names(within(suggested.getByRole("group", { name: "Development" })))).toBe(2);
});

test("a suggested skill is brought from its repository", async () => {
  const source = "https://github.com/acme/skills/tree/main/pdf";
  const pdf = { id: "https://github.com/acme/skills#pdf", name: "PDF", description: "", source, path: "pdf" };
  const { suggested } = await openPlugins([], [], [{ ...pdf, category: "code" }]);
  backend.commands.installSkillsCommand = async () => null;
  expect(suggested.queryByText("PDF")).not.toBeInTheDocument();

  await openTab("Skills");
  expect(suggested.getByText("acme/skills")).toBeInTheDocument();
  await userEvent.click(await suggested.findByRole("button", { name: "Install" }));

  await waitFor(() => expect(sent("installSkillsCommand")).toEqual([{ source, paths: ["pdf"] }]));
});

test("a skill is brought up to date from where it came, once it is said that the changes are lost", async () => {
  const source = "https://github.com/acme/skills/tree/next#tools/pdf";
  const { installed } = await openPlugins([{ ...style, source }]);
  backend.commands.installSkillsCommand = async () => null;
  await openTab("Skills");

  await userEvent.click(installed.getByRole("button", { name: "Update Style" }));
  useConfirm.getState().asked!.answer(true);

  const repository = "https://github.com/acme/skills/tree/next";
  await waitFor(() =>
    expect(sent("installSkillsCommand")).toEqual([{ source: repository, paths: ["tools/pdf"] }]),
  );
});
