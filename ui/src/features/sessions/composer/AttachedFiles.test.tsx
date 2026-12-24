import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach } from "vitest";
import { sent } from "@/test/backend";
import { opus, session } from "@/test/fakeBackend";
import { decodeImagesAs, notes, photo } from "@/test/files";
import { renderShell } from "@/test/renderShell";

beforeEach(() => decodeImagesAs(640, 480));

/** The files over the input of a session, after picking them. */
async function attach(files: File[], models = [opus]) {
  renderShell({ models, sessions: [session({ id: "s1", status: "waiting_user" })] }, "s1");
  await userEvent.upload(await screen.findByLabelText("Files to attach"), files);
  return screen.findByRole("list", { name: "Attached files" });
}

test("files picked are listed over the input, pictures as such", async () => {
  const list = await attach([photo(), notes()]);

  expect(await within(list).findByText("notes.md")).toBeInTheDocument();
  expect(within(list).getByRole("img", { name: "login.png" })).toHaveAttribute(
    "src",
    `data:image/png;base64,${btoa("png")}`,
  );
});

test("files are sent without text and stay in the conversation", async () => {
  const list = await attach([photo(), notes()]);
  await within(list).findByText("notes.md");

  await userEvent.click(screen.getByRole("button", { name: "Send" }));

  await waitFor(() => expect(list).not.toBeInTheDocument());
  const attachments = [
    { name: "login.png", data: btoa("png") },
    { name: "notes.md", data: btoa("# Notes") },
  ];
  expect(sent("sendMessageCommand")).toEqual([{ sessionId: "s1", text: "", attachments }]);
  expect(await screen.findByRole("img", { name: "login.png" })).toBeInTheDocument();
  expect(screen.getByText("notes.md")).toBeInTheDocument();
});

test("a file this model can't read holds the message until it is taken out", async () => {
  const blind = { ...opus, inputs: { images: false, pdfs: false, videos: false } };
  await attach([photo()], [blind]);
  await userEvent.type(screen.getByLabelText("Message for the agent"), "look");
  expect(await screen.findByText(/can't read login\.png/)).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();

  await userEvent.click(screen.getByRole("button", { name: "Remove login.png" }));

  await waitFor(() => expect(screen.getByRole("button", { name: "Send" })).toBeEnabled());
});
