// The Changes tab in the app, and what a user does in it.
import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { RepoStatus, Session } from "@/ipc/api";
import { fileChange, repoStatus, session } from "./fakeBackend";
import { renderShell } from "./renderShell";

/** What the commands sent from the project folder's changes say they are about. */
export const projectFolder = { projectId: "p1", sessionId: null };

/** Opens it for the project folder, one commit ahead with a file staged and another not, unless
 *  `status` says otherwise; with `agent`, for a session like that. */
export async function openChanges(status: Partial<RepoStatus> = {}, agent?: Partial<Session>) {
  renderShell(
    {
      sessions: agent ? [session({ id: "s1", title: "Fix", ...agent })] : [],
      status: repoStatus({
        upstream: "origin/main",
        ahead: 1,
        changes: [fileChange("a.ts", { staged: true }), fileChange("b.ts")],
        ...status,
      }),
      branches: [
        { name: "main", current: true, remote: false },
        { name: "develop", current: false, remote: false },
      ],
    },
    agent ? "s1" : null,
  );
  const panel = await screen.findByRole("region", { name: "Source control" });
  await within(panel).findAllByText("main");
  return panel;
}

/** Picks an item of the menu that the button called `menu` opens. */
export async function pick(panel: HTMLElement, menu: string, item: string | RegExp) {
  await userEvent.click(within(panel).getByRole("button", { name: menu }));
  await userEvent.click(await within(panel).findByRole("menuitem", { name: item }));
}

/** Picks an item of a submenu of the "…" menu. */
export async function pickIn(panel: HTMLElement, submenu: string, item: string) {
  await pick(panel, "More source control actions", submenu);
  const menu = await screen.findByRole("menu", { name: submenu });
  await userEvent.click(within(menu).getByRole("menuitem", { name: item }));
}

/** Types the answer to the question on screen. */
export async function answer(title: string, text: string) {
  const dialog = await screen.findByRole("dialog", { name: title });
  const field = within(dialog).getByRole("textbox");
  await userEvent.clear(field);
  await userEvent.type(field, `${text}{Enter}`);
}

/** Picks the option called `name` in the question on screen. */
export async function choose(title: string, name: string) {
  const dialog = await screen.findByRole("dialog", { name: title });
  await userEvent.click(await within(dialog).findByRole("option", { name: new RegExp(`^${name}`) }));
}

/** Presses a button of the dialog on screen. */
export async function press(title: string, button: string) {
  const dialog = await screen.findByRole("dialog", { name: title });
  await userEvent.click(within(dialog).getByRole("button", { name: button }));
}
