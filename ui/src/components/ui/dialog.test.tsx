import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { Dialog } from "./dialog";
import { DropdownMenuButton, DropdownMenuItem } from "./dropdown-menu";

/** A button that opens a dialog with a menu and a field in it. */
function App() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button onClick={() => setOpen(true)}>Rename</button>
      {open && (
        <Dialog label="Rename file" onClose={() => setOpen(false)}>
          <input aria-label="Name" />
          <DropdownMenuButton label="Folders" trigger="Folder">
            {() => <DropdownMenuItem>src</DropdownMenuItem>}
          </DropdownMenuButton>
        </Dialog>
      )}
    </>
  );
}

async function openDialog() {
  render(<App />);
  await userEvent.click(screen.getByRole("button", { name: "Rename" }));
  return screen.getByRole("dialog", { name: "Rename file" });
}

test("opening moves the focus into the dialog", async () => {
  await openDialog();

  expect(screen.getByLabelText("Name")).toHaveFocus();
});

test("Escape closes the dialog and gives the focus back", async () => {
  const dialog = await openDialog();

  await userEvent.keyboard("{Escape}");

  expect(dialog).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Rename" })).toHaveFocus();
});

test("Escape closes a menu open inside before the dialog", async () => {
  const dialog = await openDialog();
  await userEvent.click(screen.getByRole("button", { name: "Folder" }));
  const menu = screen.getByRole("menu", { name: "Folders" });

  await userEvent.keyboard("{Escape}");
  expect(menu).not.toBeInTheDocument();
  expect(dialog).toBeInTheDocument();
  await userEvent.keyboard("{Escape}");

  expect(dialog).not.toBeInTheDocument();
});

test("a click outside closes the dialog; one inside does not", async () => {
  const dialog = await openDialog();

  await userEvent.click(dialog);
  expect(dialog).toBeInTheDocument();
  await userEvent.click(dialog.parentElement!);

  expect(dialog).not.toBeInTheDocument();
});
