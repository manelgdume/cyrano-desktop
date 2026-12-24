import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Branch } from "@/ipc/api";
import { backend, sent } from "@/test/backend";
import { defaultSettings, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const branches: Branch[] = [
  { name: "main", current: true, remote: false },
  { name: "develop", current: false, remote: false },
  { name: "origin/develop", current: false, remote: true },
];

async function openMenu(from: string) {
  await userEvent.click(await screen.findByRole("button", { name: `Start from branch: ${from}` }));
  return screen.findByRole("menu", { name: "Start from branch" });
}

const send = (text: string) =>
  userEvent.type(screen.getByLabelText("Message for the agent"), `${text}{Enter}`);

test("the search finds local and remote branches", async () => {
  renderShell({ branches });
  const menu = await openMenu("main");

  expect(within(menu).getByText("Remote branches")).toBeInTheDocument();
  await userEvent.type(within(menu).getByLabelText("Search branches"), "dev");

  const found = within(menu).getAllByRole("menuitem");
  expect(found.map((item) => item.textContent)).toEqual(["develop", "origin/develop"]);
});

test("a new session can start from another branch than the checked-out one", async () => {
  renderShell({ branches });
  const menu = await openMenu("main");

  await userEvent.type(within(menu).getByLabelText("Search branches"), "dev{Enter}");
  expect(screen.getByRole("button", { name: "Start from branch: develop" })).toBeInTheDocument();
  await send("Fix the login race");

  await waitFor(() =>
    expect(sent("startAgentSessionCommand")).toEqual([
      { projectId: "p1", title: null, baseBranch: "develop" },
    ]),
  );
  expect(backend.sessions[0]!.baseBranch).toBe("develop");
});

test("once the session exists its branch is set, and can't be picked", async () => {
  renderShell({ branches });
  await screen.findByRole("button", { name: "Start from branch: main" });

  await send("Fix the login race");

  await waitFor(() =>
    expect(screen.queryByRole("button", { name: /Start from branch/ })).not.toBeInTheDocument(),
  );
});

test("a session made with New session picks its branch until it starts", async () => {
  renderShell({ branches, sessions: [session({ id: "s1" })] }, "s1");
  await openMenu("main");

  await userEvent.click(await screen.findByRole("menuitem", { name: "origin/develop" }));

  await waitFor(() => expect(backend.sessions[0]!.baseBranch).toBe("origin/develop"));
  expect(
    await screen.findByRole("button", { name: "Start from branch: origin/develop" }),
  ).toBeInTheDocument();
});

test("picking the checked-out branch goes back to following it", async () => {
  renderShell({ branches, sessions: [session({ id: "s1", baseBranch: "origin/develop" })] }, "s1");
  await openMenu("origin/develop");

  await userEvent.click(await screen.findByRole("menuitem", { name: /^main/ }));

  await waitFor(() => expect(backend.sessions[0]!.baseBranch).toBeNull());
  expect(sent("updateSessionCommand")).toEqual([{ sessionId: "s1", baseBranch: { type: "reset" } }]);
});

test("without worktrees there is no branch to pick", async () => {
  renderShell({ branches, settings: { ...defaultSettings, worktreePerAgent: false } });

  await screen.findByLabelText("Message for the agent");
  await screen.findByRole("button", { name: /^Model:/ });

  expect(screen.queryByRole("button", { name: /Start from branch/ })).not.toBeInTheDocument();
});
