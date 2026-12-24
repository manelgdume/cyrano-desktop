import { act, waitFor } from "@testing-library/react";
import { changeTo } from "@/ipc/change";
import { backend } from "@/test/backend";
import { defaultSettings } from "@/test/fakeBackend";
import { renderHookWithQuery } from "@/test/render";
import { applyPatch, useSettings, useUpdateSettings } from "./settings";

test("a patch changes only what it says", () => {
  expect(applyPatch(defaultSettings, { theme: "light", worktreePerAgent: false })).toEqual({
    ...defaultSettings,
    theme: "light",
    worktreePerAgent: false,
  });
});

test("a reset goes back to nothing, and is not the same as leaving it out", () => {
  const named = { ...defaultSettings, profileName: "Ada" };

  expect(applyPatch(named, { profileName: changeTo<string>(null) }).profileName).toBeNull();
  expect(applyPatch(named, {}).profileName).toBe("Ada");
});

test("the prompt of a mode changes without touching the others", () => {
  const before = {
    ...defaultSettings,
    agentModes: { ...defaultSettings.agentModes, plan: { prompt: "Plan" } },
  };

  const after = applyPatch(before, { agentModes: { ask: { prompt: "Ask" } } });

  expect(after.agentModes).toEqual({
    ask: { prompt: "Ask" },
    agent: { prompt: null },
    plan: { prompt: "Plan" },
  });
});

test("a setting changes at once, and goes back when it could not be saved", async () => {
  let fail: (failure: Error) => void = () => {};
  backend.commands.updateSettingsCommand = () => new Promise((_resolve, reject) => (fail = reject));
  const { result } = renderHookWithQuery(() => ({ settings: useSettings(), update: useUpdateSettings() }));
  await waitFor(() => expect(result.current.settings.data?.theme).toBe("dark"));

  act(() => result.current.update.mutate({ theme: "light" }));
  await waitFor(() => expect(result.current.settings.data?.theme).toBe("light"));
  act(() => fail(new Error("locked")));

  await waitFor(() => expect(result.current.settings.data?.theme).toBe("dark"));
});
