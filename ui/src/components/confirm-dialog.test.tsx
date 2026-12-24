import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Trash2 } from "lucide-react";
import type { ComponentProps } from "react";
import { vi } from "vitest";
import { ConfirmDialog } from "./confirm-dialog";

function ask(fields: Partial<ComponentProps<typeof ConfirmDialog>> = {}) {
  const onCancel = vi.fn();
  const onConfirm = vi.fn();
  render(
    <ConfirmDialog
      label="Delete"
      title="Delete it?"
      icon={Trash2}
      action="Delete it"
      onCancel={onCancel}
      onConfirm={onConfirm}
      {...fields}
    >
      It is lost.
    </ConfirmDialog>,
  );
  return { onCancel, onConfirm };
}

test("Escape cancels", async () => {
  const { onCancel, onConfirm } = ask();

  await userEvent.keyboard("{Escape}");

  expect(onCancel).toHaveBeenCalledOnce();
  expect(onConfirm).not.toHaveBeenCalled();
});

test("while its action is under way it neither closes nor asks for it again", async () => {
  const { onCancel, onConfirm } = ask({ pending: true });

  await userEvent.keyboard("{Escape}");
  await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
  await userEvent.click(screen.getByRole("button", { name: "Delete it" }));

  expect(onCancel).not.toHaveBeenCalled();
  expect(onConfirm).not.toHaveBeenCalled();
});

test("an action that can't be done yet can still be cancelled", async () => {
  const { onCancel } = ask({ disabled: true });
  expect(screen.getByRole("button", { name: "Delete it" })).toBeDisabled();

  await userEvent.click(screen.getByRole("button", { name: "Cancel" }));

  expect(onCancel).toHaveBeenCalledOnce();
});
