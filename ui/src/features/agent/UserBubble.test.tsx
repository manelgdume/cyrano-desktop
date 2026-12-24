import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Attachment, SessionStatus } from "@/ipc/api";
import { backend, sent } from "@/test/backend";
import { history, prompt, reply, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const notes: Attachment = {
  id: "f1",
  name: "notes.md",
  kind: "document",
  mediaType: "text/markdown",
  size: 7,
};

/** A session with two prompts, the second with a file. */
async function openPrompts(status: SessionStatus) {
  const messages = [
    prompt("u1", "Add a cache"),
    reply("a1", "Done."),
    prompt("u2", { type: "attachment", attachment: notes }, "Now add tests"),
  ];
  renderShell(
    { sessions: [session({ id: "s1", title: "Cache", status })], histories: { s1: history(messages) } },
    "s1",
  );
  backend.files.f1 = btoa("# Notes");
  await screen.findByText("Now add tests", { selector: "p" });
}

const fork = () => userEvent.click(screen.getAllByRole("button", { name: "Fork from here" })[1]!);

test("rewinding a busy agent says that it will be stopped first", async () => {
  await openPrompts("running");

  await userEvent.click(screen.getAllByRole("button", { name: "Rewind to here" })[1]!);

  expect(await screen.findByRole("dialog", { name: "Rewind session" })).toHaveTextContent(
    "The agent will be stopped first.",
  );
});

test("forking from a prompt, even of a busy agent, opens a session with what came before", async () => {
  await openPrompts("running");

  await fork();

  expect(await screen.findByRole("heading", { level: 1, name: /Cache \(fork\)/ })).toBeInTheDocument();
  expect(sent("forkSessionCommand")).toEqual([{ sessionId: "s1", messageId: "u2" }]);
  expect(await screen.findByText("Done.")).toBeInTheDocument();
  expect(screen.queryByText("Now add tests", { selector: "p" })).not.toBeInTheDocument();
});

test("forking brings the prompt and its files back to the input", async () => {
  await openPrompts("done");

  await fork();

  const list = await screen.findByRole("list", { name: "Attached files" });
  expect(within(list).getByText("notes.md")).toBeInTheDocument();
  expect(screen.getByLabelText("Message for the agent")).toHaveValue("Now add tests");
});

test("a fork that fails is told under its prompt", async () => {
  await openPrompts("done");
  backend.commands.forkSessionCommand = async () => {
    throw { kind: "conflict", message: "The branch exists already" };
  };

  await fork();

  expect(await screen.findByRole("alert")).toHaveTextContent("The branch exists already");
});
