import { changesFor, UNTOUCHED } from "./landingOptions";

test.each([
  ["nothing was chosen", UNTOUCHED],
  ["a model was picked and then the default one", { ...UNTOUCHED, model: null }],
])("a session needs no change when %s", (_what, chosen) => {
  expect(changesFor(chosen)).toBeNull();
});

test.each([
  ["the mode", { mode: "plan" }, { agentMode: "plan" }],
  [
    "the model and speed",
    { mode: "agent", model: "x/y", fast: false },
    { model: { type: "set", value: "x/y" }, fast: false },
  ],
  [
    "effort and compaction",
    { mode: "agent", effort: "low", compactAt: 200_000 },
    { effort: { type: "set", value: "low" }, compactAt: { type: "set", value: 200_000 } },
  ],
  [
    "effort and compaction back to their defaults",
    { mode: "agent", effort: null, compactAt: null },
    { effort: { type: "reset" }, compactAt: { type: "reset" } },
  ],
] as const)("choosing %s changes only that", (_what, chosen, expected) => {
  expect(changesFor(chosen)).toEqual(expected);
});
