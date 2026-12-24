import { afterEach, vi } from "vitest";
import { clearOutput, pushOutput, subscribeOutput } from "./terminalOutput";

afterEach(() => clearOutput("t1"));

test("a view that comes later gets what was said before, then what follows", () => {
  const listener = vi.fn();
  pushOutput("t1", "one ");
  pushOutput("t1", "two");

  subscribeOutput("t1", listener);
  pushOutput("t1", "three");
  pushOutput("t2", "of another");

  expect(listener.mock.calls).toEqual([["one two"], ["three"]]);
  clearOutput("t2");
});

test("a view that is gone gets nothing more", () => {
  const listener = vi.fn();
  const stop = subscribeOutput("t1", listener);

  stop();
  pushOutput("t1", "late");

  expect(listener).not.toHaveBeenCalled();
});

test("only the end of a long output is kept", () => {
  const listener = vi.fn();
  pushOutput("t1", "start");
  pushOutput("t1", "x".repeat(256 * 1024 - 3) + "end");

  subscribeOutput("t1", listener);

  const [replayed] = listener.mock.calls[0] as [string];
  expect(replayed).toHaveLength(256 * 1024);
  expect(replayed.startsWith("x")).toBe(true);
  expect(replayed.endsWith("end")).toBe(true);
});

test("a terminal that starts again starts blank", () => {
  const listener = vi.fn();
  pushOutput("t1", "before");

  clearOutput("t1");
  subscribeOutput("t1", listener);

  expect(listener).not.toHaveBeenCalled();
});
