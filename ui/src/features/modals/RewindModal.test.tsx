import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { RewindFiles } from "@/ipc/api";
import { backend, sent } from "@/test/backend";
import { history, prompt, reply, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

/** Asks to rewind a session to the second of its two prompts, which takes back these files. */
async function askToRewind(
  listFiles = async (): Promise<RewindFiles> => ({
    restored: ["src/cache.ts"],
    editedByOthers: [],
  }),
) {
  const messages = [
    prompt("u1", "Add a cache"),
    reply("a1", "Done."),
    prompt("u2", "Now add tests"),
    reply("a2", "Added."),
  ];
  const agent = session({ id: "s1", title: "Cache", status: "done", worktreePath: "/wt/cache" });
  renderShell({ sessions: [agent], histories: { s1: history(messages) } }, "s1");
  backend.commands.listRewindFilesCommand = listFiles;
  await screen.findByText("Now add tests", { selector: "p" });
  await userEvent.click(screen.getAllByRole("button", { name: "Rewind to here" })[1]!);
  return screen.findByRole("dialog", { name: "Rewind session" });
}

const confirmIn = (dialog: HTMLElement) =>
  within(dialog).getByRole("button", { name: "Rewind and discard changes" });

test("rewinding says first what is lost, and cancelling changes nothing", async () => {
  const dialog = await askToRewind();
  expect(await within(dialog).findByText("The file the agent changed goes back")).toBeInTheDocument();
  expect(within(dialog).getByText(/\(2 messages\)/)).toBeInTheDocument();

  await userEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));

  await waitFor(() => expect(dialog).not.toBeInTheDocument());
  expect(sent("rewindSessionCommand")).toEqual([]);
});

test("rewinding cuts the conversation and puts the prompt back in the input", async () => {
  const dialog = await askToRewind();
  await within(dialog).findByText("The file the agent changed goes back");

  await userEvent.click(confirmIn(dialog));

  await waitFor(() => expect(screen.queryByText("Added.")).not.toBeInTheDocument());
  expect(sent("rewindSessionCommand")).toEqual([{ sessionId: "s1", messageId: "u2" }]);
  expect(screen.queryByText("Now add tests", { selector: "p" })).not.toBeInTheDocument();
  expect(screen.getByText("Done.")).toBeInTheDocument();
  expect(screen.getByLabelText("Message for the agent")).toHaveValue("Now add tests");
});

test("the files that someone else edited too are named before confirming", async () => {
  const dialog = await askToRewind(async () => ({
    restored: ["src/a.ts", "src/b.ts"],
    editedByOthers: ["src/a.ts"],
  }));

  expect(await within(dialog).findByText("The 2 files the agent changed go back")).toBeInTheDocument();
  expect(within(dialog).getByText(/Those edits are lost/)).toBeInTheDocument();
  expect(
    within(dialog)
      .getAllByRole("listitem")
      .map((item) => item.textContent),
  ).toEqual(["src/a.ts"]);
});

test("a rewind that takes back no files says so", async () => {
  const dialog = await askToRewind(async () => ({ restored: [], editedByOthers: [] }));

  expect(await within(dialog).findByText(/^No files change\./)).toBeInTheDocument();
  expect(confirmIn(dialog)).toBeEnabled();
});

test("it can't be confirmed until what is lost is known", async () => {
  let answer!: (files: RewindFiles) => void;
  const dialog = await askToRewind(() => new Promise((resolve) => (answer = resolve)));
  expect(confirmIn(dialog)).toBeDisabled();

  answer({ restored: ["src/a.ts"], editedByOthers: [] });

  await waitFor(() => expect(confirmIn(dialog)).toBeEnabled());
});

test("if the files can't be checked it says why and does not rewind", async () => {
  const dialog = await askToRewind(async () => {
    throw new Error("git is not installed");
  });

  expect(await within(dialog).findByText(/git is not installed/)).toBeInTheDocument();
  expect(confirmIn(dialog)).toBeDisabled();
});
