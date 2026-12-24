import { applyChange, changeTo } from "./change";

test("null resets and anything else is set, even what looks empty", () => {
  expect(changeTo(null)).toEqual({ type: "reset" });
  expect(changeTo("dev")).toEqual({ type: "set", value: "dev" });
  expect(changeTo(0)).toEqual({ type: "set", value: 0 });
});

test.each([
  ["nothing keeps", "dev", undefined, "dev"],
  ["null keeps", "dev", null, "dev"],
  ["a reset takes away", "dev", { type: "reset" }, null],
  ["a set replaces", "dev", { type: "set", value: "main" }, "main"],
  ["a set fills", null, { type: "set", value: "main" }, "main"],
] as const)("%s what is stored", (_what, stored, change, expected) => {
  expect(applyChange<string>(stored, change)).toBe(expected);
});
