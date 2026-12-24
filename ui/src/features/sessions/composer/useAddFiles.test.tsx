import { fireEvent, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach } from "vitest";
import { session } from "@/test/fakeBackend";
import { decodeImagesAs, notes, photo } from "@/test/files";
import { renderShell } from "@/test/renderShell";

beforeEach(() => decodeImagesAs(640, 480));

/** The session's own input, not the landing's while it loads. */
function openInput() {
  renderShell({ sessions: [session({ id: "s1", status: "waiting_user" })] }, "s1");
  return screen.findByPlaceholderText("Ask the agent to change something…");
}

const drop = (...files: File[]) => fireEvent.drop(window, { dataTransfer: { files, types: ["Files"] } });

test("a picture pasted is attached", async () => {
  const input = await openInput();

  fireEvent.paste(input, { clipboardData: { files: [photo()], types: ["Files"] } });

  expect(await screen.findByRole("img", { name: "login.png" })).toBeInTheDocument();
});

test("the picture Word copies along with a text is not attached", async () => {
  const input = await openInput();

  fireEvent.paste(input, { clipboardData: { files: [photo()], types: ["text/plain", "Files"] } });
  drop(notes());

  expect(await screen.findByText("notes.md")).toBeInTheDocument();
  expect(screen.queryByRole("img", { name: "login.png" })).not.toBeInTheDocument();
});

test("files dropped on the window are attached, which says so while they are over it", async () => {
  await openInput();

  fireEvent.dragEnter(window, { dataTransfer: { files: [notes()], types: ["Files"] } });
  expect(await screen.findByText("Drop the files to attach them")).toBeInTheDocument();
  drop(notes());

  expect(await screen.findByText("notes.md")).toBeInTheDocument();
  await waitFor(() => expect(screen.queryByText("Drop the files to attach them")).not.toBeInTheDocument());
});

test("a file attached can be taken out", async () => {
  await openInput();
  drop(notes());
  await screen.findByText("notes.md");

  await userEvent.click(screen.getByRole("button", { name: "Remove notes.md" }));

  await waitFor(() => expect(screen.queryByText("notes.md")).not.toBeInTheDocument());
});

test("a file no model takes is refused", async () => {
  await openInput();

  drop(new File([new Uint8Array([77, 90, 0, 3])], "setup.exe"));

  expect(await screen.findByRole("alert")).toHaveTextContent("setup.exe can't be attached");
});

test("a message takes up to 10 files: the rest are left out", async () => {
  await openInput();

  drop(...Array.from({ length: 11 }, (_, index) => new File(["text"], `${index}.txt`)));

  expect(await screen.findByRole("alert")).toHaveTextContent("A message takes up to 10 files.");
  expect(await screen.findByText("9.txt")).toBeInTheDocument();
  expect(screen.queryByText("10.txt")).not.toBeInTheDocument();
});
