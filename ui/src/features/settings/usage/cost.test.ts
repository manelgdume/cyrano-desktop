import { setLanguage } from "@/app/i18n";
import { usageTotal } from "@/test/usage";
import { costLabel, formatDollars, missingLabel } from "./cost";

test.each([
  [0, "$0.00"],
  [0.00001, "< $0.0001"],
  [0.00421, "$0.0042"],
  [0.5, "$0.50"],
  [1234.567, "$1,234.57"],
])("%f dollars are %s", (dollars, expected) => {
  expect(formatDollars(dollars)).toBe(expected);
});

test("an amount is written as in the language of the app", () => {
  setLanguage("es");

  expect(formatDollars(12.5)).toMatch(/^12,50\s\$$/);

  setLanguage("en");
});

test.each([
  ["some calls have a price", { dollars: 2, unpricedCalls: 1, unmeasuredCalls: 2 }, "$2.00"],
  ["none has", { unpricedCalls: 5, unmeasuredCalls: 5 }, "No price"],
  ["all were cut", { unmeasuredCalls: 10 }, "Not measured"],
  ["all were local", { freeCalls: 10 }, "Free"],
  ["the provider charged nothing", { dollars: 0 }, "$0.00"],
])("when %s, the cost says so", (_when, total, expected) => {
  expect(costLabel(usageTotal(total))).toBe(expected);
});

test("a cost says which calls it leaves out", () => {
  expect(missingLabel(usageTotal({ unpricedCalls: 1, unmeasuredCalls: 2 }))).toBe(
    "1 without a price · 2 not measured",
  );
  expect(missingLabel(usageTotal({}))).toBeNull();
  // Its cost already says it.
  expect(missingLabel(usageTotal({ unpricedCalls: 10 }))).toBeNull();
});
