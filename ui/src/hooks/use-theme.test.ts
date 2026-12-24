import { act, renderHook } from "@testing-library/react";
import { afterEach, vi } from "vitest";
import type { Theme } from "@/ipc/api";
import { useTheme } from "./use-theme";

afterEach(() => void vi.unstubAllGlobals());

/** The system's theme, which jsdom doesn't have; returns how to change it. */
function useSystem(initial: "light" | "dark") {
  const media = Object.assign(new EventTarget(), { matches: initial === "light" });
  vi.stubGlobal("matchMedia", () => media);
  return (next: "light" | "dark") => {
    media.matches = next === "light";
    act(() => void media.dispatchEvent(new Event("change")));
  };
}

const shown = () => document.documentElement.className;

test.each<[Theme | undefined, "light" | "dark", string]>([
  ["light", "dark", "light"],
  ["dark", "light", "dark"],
  ["system", "light", "light"],
  ["system", "dark", "dark"],
  [undefined, "light", "dark"],
])("the theme %s on a %s system shows %s", (theme, system, expected) => {
  useSystem(system);

  renderHook(() => useTheme(theme));

  expect(shown()).toBe(expected);
});

test("the system theme is followed as it changes, and only when it is the one chosen", () => {
  const changeSystem = useSystem("dark");
  const { rerender } = renderHook(({ theme }: { theme: Theme }) => useTheme(theme), {
    initialProps: { theme: "system" },
  });

  changeSystem("light");
  expect(shown()).toBe("light");
  rerender({ theme: "dark" });
  changeSystem("light");

  expect(shown()).toBe("dark");
});
