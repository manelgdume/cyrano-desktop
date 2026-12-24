import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { useListCursor } from "./use-list-cursor";

const onEnter = vi.fn();

function List({ count }: { count: number }) {
  const { at, onKeyDown } = useListCursor(count, onEnter);
  return <input aria-label="Search" data-at={at} onKeyDown={onKeyDown} />;
}

/** The search of a list of `count`, after pressing some keys in it. */
async function press(count: number, pressed: string) {
  onEnter.mockReset();
  const view = render(<List count={count} />);
  const field = screen.getByLabelText("Search");
  await userEvent.type(field, pressed);
  return { ...view, field };
}

test.each([
  [3, "{ArrowDown}", 1],
  [3, "{ArrowDown>3/}", 0],
  [3, "{ArrowUp}", 2],
  [0, "{ArrowDown}", 0],
  [0, "{ArrowUp}", 0],
])("in a list of %i, %s picks row %i", async (count, pressed, expected) => {
  const { field } = await press(count, pressed);

  expect(field).toHaveAttribute("data-at", String(expected));
});

test("Enter picks the row the cursor is at", async () => {
  await press(3, "{ArrowDown}{Enter}");

  expect(onEnter.mock.calls).toEqual([[1]]);
});

test("the cursor stays inside a list that gets shorter", async () => {
  const { field, rerender } = await press(5, "{ArrowUp}");

  rerender(<List count={2} />);

  expect(field).toHaveAttribute("data-at", "1");
});
