import { fireEvent } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import { revealScrollbarsOnScroll } from "./scrollbars";

let stop: () => void;
beforeEach(() => {
  vi.useFakeTimers();
  stop = revealScrollbarsOnScroll();
});
afterEach(() => {
  stop();
  vi.useRealTimers();
});

const addBox = () => document.body.appendChild(document.createElement("div"));
const isMarked = (box: Element) => box.hasAttribute("data-scrolling");

test("an element is marked while it scrolls and a moment after", () => {
  const box = addBox();

  fireEvent.scroll(box);
  vi.advanceTimersByTime(800);
  fireEvent.scroll(box);
  vi.advanceTimersByTime(800);
  expect(isMarked(box)).toBe(true);
  vi.advanceTimersByTime(100);

  expect(isMarked(box)).toBe(false);
});

test("nothing is marked once it is stopped", () => {
  const box = addBox();

  stop();
  fireEvent.scroll(box);

  expect(isMarked(box)).toBe(false);
});
