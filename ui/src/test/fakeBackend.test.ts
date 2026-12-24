import { createFakeBackend, defaultSettings, session } from "./fakeBackend";

const chosen = { model: "a/b", effort: "low", compactAt: 5, baseBranch: "dev" } as const;

/** A backend where everything that has a default was chosen, and how to ask it for changes. */
function startChosen() {
  const { commands, sessions, settings } = createFakeBackend({
    sessions: [session({ id: "s1", ...chosen })],
    settings: { ...defaultSettings, profileName: "Ada", defaultModel: "a/b" },
  });
  return {
    sessions,
    settings,
    updateSession: (changes: object) =>
      commands.updateSessionCommand!({ sessionId: "s1", ...changes } as never),
    updateSettings: (patch: object) => commands.updateSettingsCommand!({ patch } as never),
  };
}

const blank = { type: "set", value: "" };

test("what is left out of a session's update is kept", async () => {
  const { sessions, updateSession } = startChosen();

  await updateSession({ model: null });

  expect(sessions[0]).toMatchObject(chosen);
});

test("what is left out of the settings' update is kept", async () => {
  const { settings, updateSettings } = startChosen();

  expect(await updateSettings({ defaultModel: null })).toEqual({ settings });
});

test("setting something blank in a session resets it", async () => {
  const { sessions, updateSession } = startChosen();

  await updateSession({ model: blank, compactAt: { type: "set", value: 0 }, baseBranch: blank });

  expect(sessions[0]).toMatchObject({ model: null, effort: "low", compactAt: null, baseBranch: null });
});

test("setting something blank in the settings resets it", async () => {
  const { updateSettings } = startChosen();

  expect(
    await updateSettings({ profileName: { type: "set", value: "  " }, defaultModel: blank }),
  ).toMatchObject({ settings: { profileName: null, defaultModel: null } });
});

test.each([{ model: "" }, { model: "x/y" }, { effort: "default" }, { compactAt: 0 }, { baseBranch: "" }])(
  "a session's old plain value is refused: %o",
  async (changes) => {
    const { sessions, updateSession } = startChosen();

    await expect(updateSession(changes)).rejects.toThrow(/not a change/);

    expect(sessions[0]).toMatchObject(chosen);
  },
);

test.each([{ profileName: "Ada" }, { profileName: "" }, { defaultModel: "" }])(
  "a setting's old plain value is refused: %o",
  async (patch) => {
    await expect(startChosen().updateSettings(patch)).rejects.toThrow(/not a change/);
  },
);
