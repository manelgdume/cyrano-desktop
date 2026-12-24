import { createEvent, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, vi } from "vitest";
import { ResizeHandle } from "./resize-handle";

const onResize = vi.fn();
const onReset = vi.fn();
beforeEach(() => void vi.resetAllMocks());

/** The handle on that edge of a panel 300 px wide. */
function showHandle(edge: "left" | "right") {
  render(
    <ResizeHandle
      label="Resize"
      edge={edge}
      width={300}
      min={200}
      max={400}
      onResize={onResize}
      onReset={onReset}
    />,
  );
  const handle = screen.getByRole("separator", { name: "Resize" });
  handle.setPointerCapture = () => {}; // not in jsdom
  return handle;
}

test.each([
  ["right", "{ArrowRight}", 316],
  ["right", "{ArrowLeft}", 284],
  ["left", "{ArrowRight}", 284],
  ["left", "{ArrowLeft}", 316],
] as const)("on the %s edge, %s makes it %i px", async (edge, pressed, expected) => {
  showHandle(edge).focus();

  await userEvent.keyboard(pressed);

  expect(onResize.mock.calls).toEqual([[expected]]);
});

test("dragging away from the panel widens it, until it is let go", () => {
  const handle = showHandle("left");
  // jsdom's pointer events carry no coordinates.
  const pointer = (type: "pointerDown" | "pointerMove" | "pointerUp", clientX: number) =>
    fireEvent(handle, Object.assign(createEvent[type](handle), { clientX, button: 0 }));

  pointer("pointerDown", 500);
  pointer("pointerMove", 460);
  pointer("pointerUp", 460);
  pointer("pointerMove", 100);

  expect(onResize.mock.calls).toEqual([[340]]);
});

test("a double click goes back to the width it had", async () => {
  await userEvent.dblClick(showHandle("right"));

  expect(onReset).toHaveBeenCalledOnce();
});
