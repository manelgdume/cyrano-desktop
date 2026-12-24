import { act, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const input = () => screen.getByRole("textbox", { name: "Message for the agent" });

/** The input of the session called A, among two. */
async function openInput(status: "done" | "running" = "done") {
  const sessions = [
    session({ id: "a", status, title: "A" }),
    session({ id: "b", status: "done", title: "B" }),
  ];
  renderShell({ sessions }, "a");
  await screen.findByRole("heading", { name: "A" });
}

test("each session keeps its own unsent text", async () => {
  await openInput();
  await userEvent.type(input(), "drop the users table");

  act(() => useUi.getState().openSession("b"));
  await screen.findByRole("heading", { name: "B" });
  expect(input()).toHaveValue("");
  act(() => useUi.getState().openSession("a"));
  await screen.findByRole("heading", { name: "A" });

  expect(input()).toHaveValue("drop the users table");
});

test("Shift+Enter is a new line, and Enter sends the text without the space around it", async () => {
  await openInput();

  await userEvent.type(input(), " one{Shift>}{Enter}{/Shift}two {Enter}");

  expect(await screen.findByText(/^one\s+two$/, { selector: "p" })).toBeInTheDocument();
  expect(sent("sendMessageCommand")).toEqual([{ sessionId: "a", text: "one\ntwo", attachments: [] }]);
  expect(input()).toHaveValue("");
});

test("nothing is sent while there is only space", async () => {
  await openInput();

  await userEvent.type(input(), "  {Enter}");

  expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
  expect(sent("sendMessageCommand")).toEqual([]);
});

test("nothing is sent while the agent works", async () => {
  await openInput("running");

  await userEvent.type(input(), "go on{Enter}");

  expect(input()).toHaveValue("go on");
  expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();
  expect(sent("sendMessageCommand")).toEqual([]);
});

test("a prompt that could not be sent stays in the input, with why", async () => {
  await openInput();
  backend.commands.sendMessageCommand = async () => {
    throw { kind: "conflict", message: "The agent is still finishing" };
  };

  await userEvent.type(input(), "go on{Enter}");

  expect(await screen.findByRole("alert")).toHaveTextContent("The agent is still finishing");
  expect(input()).toHaveValue("go on");
});
