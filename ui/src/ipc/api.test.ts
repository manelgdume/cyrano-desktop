import { asNumber, asString, errorMessage, field } from "./api";

test.each([
  ["the backend's", { kind: "conflict", message: "It exists already" }, "It exists already"],
  ["an Error's", new Error("Broken"), "Broken"],
  ["any other", "just text", "just text"],
])("%s message is told", (_whose, failure, expected) => {
  expect(errorMessage(failure)).toBe(expected);
});

test.each([
  ["an object", { path: "a.ts" }, "a.ts"],
  ["a list", ["a.ts"], undefined],
  ["nothing", null, undefined],
])("a field is read from %s", (_what, json, expected) => {
  expect(field(json, "path")).toBe(expected);
});

test("a value of another type is not taken", () => {
  expect([asString("a"), asString(1)]).toEqual(["a", undefined]);
  expect([asNumber(1), asNumber("1")]).toEqual([1, undefined]);
});
