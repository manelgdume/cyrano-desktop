import { act, renderHook } from "@testing-library/react";
import { usePromise } from "./use-promise";

const read = (initial: string | Promise<string>) =>
  renderHook((source: string | Promise<string>) => usePromise(source), { initialProps: initial });

test("a value that is there already needs no wait", () => {
  expect(read("ready").result.current).toEqual({ data: "ready" });
});

test("a promise gives nothing until it settles, and then its value or its error", async () => {
  const good = read(Promise.resolve("done"));
  const bad = read(Promise.reject("failed"));
  expect([good.result.current, bad.result.current]).toEqual([{}, {}]);

  await act(async () => {});

  expect([good.result.current, bad.result.current]).toEqual([{ data: "done" }, { error: "failed" }]);
});

test("a promise that is no longer asked about is not listened to", async () => {
  let settle: (value: string) => void = () => {};
  const { result, rerender } = read(new Promise((resolve) => (settle = resolve)));

  rerender("newer");
  await act(async () => settle("older"));

  expect(result.current).toEqual({ data: "newer" });
});
