import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { SessionOverview } from "@/ipc/api";
import { terminalTab, useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { overview, session, terminal } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const sessions = () => [
  session({ id: "a", title: "Migrate to React 19", status: "done", updatedAt: "2026-01-01T00:00:00Z" }),
  session({ id: "b", title: "Docs", updatedAt: "2026-01-03T00:00:00Z" }),
];

async function openSearch() {
  renderShell({ sessions: sessions(), terminals: [terminal({ id: "t1", title: "Logs" })] });
  await screen.findByText("Docs");
  await userEvent.keyboard("{Control>}k{/Control}");
  const dialog = await screen.findByRole("dialog", { name: "Search" });
  return {
    dialog,
    field: within(dialog).getByLabelText("Search sessions and commands"),
    selected: () => within(dialog).getByRole("option", { selected: true }),
  };
}

test("Ctrl+K finds a session by title and opens it", async () => {
  const { field } = await openSearch();

  await userEvent.type(field, "react{Enter}");

  expect(await screen.findByRole("heading", { level: 1, name: "Migrate to React 19" })).toBeInTheDocument();
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
});

test("before searching, the last sessions used come first, then the terminals and commands", async () => {
  const { dialog } = await openSearch();

  const options = within(dialog).getAllByRole("option");
  expect(options.map((option) => option.textContent!.split("api ·")[0])).toEqual([
    "Docs",
    "Migrate to React 19",
    "Logs",
    "New agentCtrl N",
    "New terminalCtrl `",
    "Add project…",
    "Plugins",
    "Models and API keys",
    "SettingsCtrl ,",
  ]);
});

test("the backend also finds what was said in a session, from two letters on", async () => {
  const { dialog, field } = await openSearch();
  backend.commands.searchSessionsCommand = async () => ({ sessions: [overview(sessions()[0]!)] });

  await userEvent.type(field, "ca");

  expect(await within(dialog).findByRole("option", { name: /Migrate to React 19/ })).toBeInTheDocument();
  expect(sent("searchSessionsCommand")).toEqual([{ query: "ca" }]);
});

test("the arrows stop at the ends, and a new search starts at the top", async () => {
  const { field, selected } = await openSearch();

  await userEvent.type(field, "{ArrowUp}");
  expect(selected()).toHaveTextContent("Docs");
  await userEvent.type(field, "{ArrowDown>12/}");
  expect(selected()).toHaveTextContent("Settings");
  await userEvent.type(field, "models{Enter}");

  expect(useUi.getState()).toMatchObject({ modal: "settings", section: "models" });
});

test("a terminal opens in the side panel", async () => {
  const { field } = await openSearch();

  await userEvent.type(field, "logs{Enter}");

  expect(useUi.getState()).toMatchObject({ activeId: null, panelTab: terminalTab("t1") });
});

test("a command runs, with the search closed", async () => {
  const { field } = await openSearch();

  await userEvent.type(field, "api keys{Enter}");

  expect(useUi.getState()).toMatchObject({ modal: "settings", section: "models" });
});

test("a search that finds nothing says so", async () => {
  const { dialog, field } = await openSearch();

  await userEvent.type(field, "zzz{Enter}");

  expect(await within(dialog).findByText("No sessions match.")).toBeInTheDocument();
});

test("an arrow pressed before there are results does not lose the first one", async () => {
  const { dialog, field, selected } = await openSearch();
  let answer!: (found: { sessions: SessionOverview[] }) => void;
  backend.commands.searchSessionsCommand = () => new Promise((resolve) => (answer = resolve));
  await userEvent.type(field, "zz{ArrowDown}");
  expect(within(dialog).queryByRole("option")).not.toBeInTheDocument();

  answer({ sessions: [overview(sessions()[0]!)] });

  await within(dialog).findByRole("option", { name: /Migrate to React 19/ });
  expect(selected()).toHaveTextContent("Migrate to React 19");
});
