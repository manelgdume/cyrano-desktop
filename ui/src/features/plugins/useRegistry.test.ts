import { act } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import { sent } from "@/test/backend";
import { renderHookWithQuery } from "@/test/render";
import { useRegistry } from "./useRegistry";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

/** What the registry was asked for once `texts` were typed, one fast after another. */
async function searchesFor(...texts: string[]) {
  let typed = "";
  const { rerender, result } = renderHookWithQuery(() => useRegistry(typed));
  for (const text of texts) {
    typed = text;
    rerender();
    await pass(300);
  }
  await pass(350);
  return {
    searches: sent("searchRegistryCommand").map((request) => request.search),
    search: result.current.search,
  };
}

test("the registry is searched once typing stops, without the space around", async () => {
  expect(await searchesFor("git", "github ")).toEqual({ searches: ["github"], search: "github" });
});

test("nothing is asked for without a search, or with one too short", async () => {
  expect(await searchesFor("", " gi ")).toEqual({ searches: [], search: null });
});
