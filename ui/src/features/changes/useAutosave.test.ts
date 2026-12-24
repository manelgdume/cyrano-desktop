import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import { AUTOSAVE_MS } from "@/lib/autosave";
import { useAutosave } from "./useAutosave";

const save = vi.fn<(path: string, text: string) => Promise<unknown>>();

beforeEach(() => {
  vi.useFakeTimers();
  save.mockReset().mockResolvedValue(null);
});
afterEach(() => void vi.useRealTimers());

/** The draft of `a.ts`, which holds `old`. */
const editFile = () =>
  renderHook((file) => useAutosave({ enabled: true, save, ...file }), {
    initialProps: { path: "a.ts", content: "old" as string | null },
  });
type Editor = ReturnType<typeof editFile>["result"];

const type = (editor: Editor, text: string) => act(() => editor.current.change(text));
const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

test("typing saves once it stops for a while", async () => {
  const { result } = editFile();

  type(result, "n");
  await pass(AUTOSAVE_MS - 1);
  type(result, "new");
  await pass(AUTOSAVE_MS - 1);
  expect(save).not.toHaveBeenCalled();
  await pass(1);

  expect(save.mock.calls).toEqual([["a.ts", "new"]]);
  expect(result.current).toMatchObject({ dirty: false, savedOnce: true });
});

test("flush saves at once, and only what changed", async () => {
  const { result } = editFile();

  act(() => result.current.flush());
  expect(save).not.toHaveBeenCalled();
  type(result, "new");
  await act(async () => result.current.flush());

  expect(save.mock.calls).toEqual([["a.ts", "new"]]);
});

test("what is typed while a save is under way is saved after it", async () => {
  let land: (response: unknown) => void = () => {};
  save.mockImplementationOnce(() => new Promise((resolve) => (land = resolve)));
  const { result } = editFile();
  type(result, "one");
  await pass(AUTOSAVE_MS);

  type(result, "two");
  await pass(AUTOSAVE_MS * 2);
  expect(save).toHaveBeenCalledTimes(1);
  await act(async () => land(null));
  await pass(AUTOSAVE_MS);

  expect(save.mock.calls).toEqual([
    ["a.ts", "one"],
    ["a.ts", "two"],
  ]);
});

test("a save that failed is not retried until there is more typing", async () => {
  let fail: (failure: Error) => void = () => {};
  save.mockImplementationOnce(() => new Promise((_resolve, reject) => (fail = reject)));
  const { result } = editFile();
  type(result, "new");
  await pass(AUTOSAVE_MS);
  await act(async () => fail(new Error("full")));
  await pass(AUTOSAVE_MS * 5);
  expect(save).toHaveBeenCalledTimes(1);
  expect(result.current.error).toEqual(new Error("full"));

  type(result, "newer");
  expect(result.current.error).toBeNull();
  await pass(AUTOSAVE_MS);

  expect(save).toHaveBeenLastCalledWith("a.ts", "newer");
});

test("switching file saves what was left in the one before", () => {
  const { result, rerender } = editFile();
  type(result, "new");

  rerender({ path: "b.ts", content: null });

  expect(save.mock.calls).toEqual([["a.ts", "new"]]);
  expect(result.current.draft).toBeNull();
});

test("closing the file saves what was left", () => {
  const { result, unmount } = editFile();
  type(result, "new");

  unmount();

  expect(save.mock.calls).toEqual([["a.ts", "new"]]);
});

test.each([
  ["takes the place of a draft with nothing typed", null, "changed"],
  ["does not overwrite what was typed", "typed", "typed"],
])("a change on disk %s", (_what, typed, expected) => {
  const { result, rerender } = editFile();
  if (typed) type(result, typed);

  rerender({ path: "a.ts", content: "changed" });

  expect(result.current.draft).toBe(expected);
});
