import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { DropdownMenu, DropdownMenuButton, DropdownMenuItem, DropdownMenuSub } from "./dropdown-menu";

const onClose = vi.fn();
const onSelect = vi.fn();

/** An open menu with an item that is off, and a submenu. */
function openMenu() {
  onClose.mockReset();
  onSelect.mockReset();
  render(
    <DropdownMenu open onClose={onClose} label="File">
      <DropdownMenuItem autoFocus onSelect={() => onSelect("open")}>
        Open
      </DropdownMenuItem>
      <DropdownMenuItem disabled onSelect={() => onSelect("save")}>
        Save
      </DropdownMenuItem>
      <DropdownMenuSub label="Export">
        <DropdownMenuItem onSelect={() => onSelect("pdf")}>PDF</DropdownMenuItem>
        <DropdownMenuItem checked onSelect={() => onSelect("html")}>
          HTML
        </DropdownMenuItem>
      </DropdownMenuSub>
      <DropdownMenuItem onSelect={() => onSelect("close")}>Close</DropdownMenuItem>
    </DropdownMenu>,
  );
}

test.each([
  ["{ArrowDown}", "Export"],
  ["{ArrowDown>3/}", "Open"],
  ["{ArrowUp}", "Close"],
  ["{End}", "Close"],
  ["{End}{Home}", "Open"],
])("from the first item, %s goes to %s: round the ends and over what is off", async (pressed, expected) => {
  openMenu();

  await userEvent.keyboard(pressed);

  expect(screen.getByRole("menuitem", { name: expected })).toHaveFocus();
});

test("with no item focused, the arrows start at the ends", async () => {
  openMenu();
  screen.getByRole("menuitem", { name: "Open" }).blur();
  screen.getByRole("menu").tabIndex = -1;
  screen.getByRole("menu").focus();

  await userEvent.keyboard("{ArrowUp}");

  expect(screen.getByRole("menuitem", { name: "Close" })).toHaveFocus();
});

test("Enter picks the item", async () => {
  openMenu();

  await userEvent.keyboard("{End}{Enter}");

  expect(onSelect.mock.calls).toEqual([["close"]]);
});

test("a submenu is entered with the right arrow, and left with the left one", async () => {
  openMenu();

  await userEvent.keyboard("{ArrowDown}{ArrowRight}");
  expect(await screen.findByRole("menuitem", { name: "PDF" })).toHaveFocus();
  await userEvent.keyboard("{ArrowDown}");
  expect(screen.getByRole("menuitemradio", { name: "HTML" })).toHaveFocus();
  await userEvent.keyboard("{ArrowLeft}");

  expect(screen.getByRole("menuitem", { name: "Export" })).toHaveFocus();
  expect(screen.queryByRole("menu", { name: "Export" })).not.toBeInTheDocument();
});

test("Enter opens a submenu with its first item focused", async () => {
  openMenu();

  await userEvent.keyboard("{ArrowDown}{Enter}{Enter}");

  expect(onSelect.mock.calls).toEqual([["pdf"]]);
});

test("the pointer opens a submenu by staying on its item, and closes it by staying on another", async () => {
  openMenu();

  await userEvent.hover(screen.getByRole("menuitem", { name: "Export" }));
  expect(screen.queryByRole("menu", { name: "Export" })).not.toBeInTheDocument();
  const submenu = await screen.findByRole("menu", { name: "Export" });
  await userEvent.hover(screen.getByRole("menuitem", { name: "Close" }));

  await waitFor(() => expect(submenu).not.toBeInTheDocument());
});

test("Escape closes the menu", async () => {
  openMenu();

  await userEvent.keyboard("{Escape}");

  expect(onClose).toHaveBeenCalledOnce();
});

test("a click outside closes the menu", async () => {
  openMenu();

  await userEvent.click(screen.getByRole("button", { name: "Close menu" }));

  expect(onClose).toHaveBeenCalledOnce();
});

test("a menu button opens its menu, and its items can close it", async () => {
  render(
    <DropdownMenuButton label="Add" trigger="Add…">
      {(close) => <DropdownMenuItem onSelect={close}>File</DropdownMenuItem>}
    </DropdownMenuButton>,
  );

  await userEvent.click(screen.getByRole("button", { name: "Add…" }));
  expect(screen.getByRole("button", { name: "Add…" })).toHaveAttribute("aria-expanded", "true");
  await userEvent.click(screen.getByRole("menuitem", { name: "File" }));

  await waitFor(() => expect(screen.queryByRole("menu")).not.toBeInTheDocument());
});
