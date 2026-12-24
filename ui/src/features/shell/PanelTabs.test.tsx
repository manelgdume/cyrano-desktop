import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { terminalTab, useUi } from "@/stores/ui";
import { sent } from "@/test/backend";
import { repoStatus, terminal } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

/** The side panel, on Changes. */
async function openPanel(...ids: string[]) {
  const terminals = ids.map((id) => terminal({ id, title: `Terminal ${id}` }));
  useUi.setState({ panelTabs: ["changes", ...ids.map(terminalTab)] });
  renderShell({ terminals, status: repoStatus() });
  const side = await screen.findByRole("region", { name: "Side panel" });
  return { side, tabs: within(side).getByRole("tablist", { name: "Panel tabs" }) };
}

async function open(side: HTMLElement, item: RegExp) {
  await userEvent.click(within(side).getByRole("button", { name: "Open in side panel" }));
  await userEvent.click(await screen.findByRole("menuitem", { name: item }));
}

test("Changes and Files are there once each: opening one again selects its tab", async () => {
  const { side, tabs } = await openPanel();
  expect(within(tabs).getByRole("tab", { name: /Changes/, selected: true })).toBeInTheDocument();

  await open(side, /Files/);
  expect(await within(tabs).findByRole("tab", { name: "Files", selected: true })).toBeInTheDocument();
  await open(side, /Changes/);

  expect(within(tabs).getByRole("tab", { name: /Changes/, selected: true })).toBeInTheDocument();
  expect(within(tabs).getAllByRole("tab")).toHaveLength(2);
});

test("there can be any number of terminals, each in a tab", async () => {
  const { side, tabs } = await openPanel();

  await open(side, /New terminal/);
  expect(await within(tabs).findByRole("tab", { name: /Terminal/, selected: true })).toBeInTheDocument();
  expect(await within(side).findByRole("application", { name: /Terminal/ })).toBeInTheDocument();
  await open(side, /New terminal/);

  await waitFor(() => expect(within(tabs).getAllByRole("tab")).toHaveLength(3));
});

test("closing a terminal's tab ends its shell", async () => {
  const { tabs } = await openPanel("t1", "t2");

  await userEvent.click(await within(tabs).findByRole("button", { name: "Close Terminal t1" }));

  await waitFor(() => expect(sent("closeTerminalCommand")).toEqual([{ terminalId: "t1" }]));
  expect(within(tabs).getAllByRole("tab")).toHaveLength(2);
});

test("closing Changes ends nothing", async () => {
  const { side, tabs } = await openPanel();

  await userEvent.click(within(tabs).getByRole("button", { name: "Close Changes" }));

  expect(await within(side).findByText("Nothing open in the side panel.")).toBeInTheDocument();
  expect(sent("closeTerminalCommand")).toEqual([]);
});
