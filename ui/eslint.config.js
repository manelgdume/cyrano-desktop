import js from "@eslint/js";
import globals from "globals";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

/** `name(…)`, and `name.each(…)(…)` or `name.skip(…)`. */
const callOf = (name) => `CallExpression:matches([callee.name="${name}"], [callee.object.name="${name}"])`;

/** What tests don't use, and what they use instead. */
const testRestrictions = [
  {
    selector:
      'CallExpression:matches([callee.name="setTimeout"], [callee.object.name=/^(window|globalThis)$/][callee.property.name="setTimeout"])',
    message:
      "A test doesn't wait for a fixed time: use `findBy…` or `waitFor` for what should show, or `vi.useFakeTimers()`.",
  },
  { selector: callOf("it"), message: "Use `test`, with a name that says the behaviour." },
  {
    selector: callOf("describe"),
    message: "Tests are not nested: use `test` with a full name, or another file for another subject.",
  },
];
const backendCalls = {
  selector: 'MemberExpression[object.name="backend"][property.name="calls"]',
  message: 'Use `sent("someCommand")`: what the UI sent with it, once per call.',
};

export default tseslint.config(
  { ignores: ["dist", "coverage", "src/ipc/bindings.ts"] },
  {
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    files: ["**/*.{ts,tsx}"],
    languageOptions: { ecmaVersion: 2022, globals: globals.browser },
    plugins: { "react-hooks": reactHooks },
    rules: { ...reactHooks.configs.recommended.rules, "no-nested-ternary": "error" },
  },
  {
    files: ["**/*.{ts,tsx}"],
    rules: {
      // Names say what they hold: only `t` (translations), `_` (unused) and coordinates are this short.
      "id-length": ["error", { min: 2, exceptions: ["t", "_", "x", "y"], properties: "never" }],
    },
  },
  {
    files: ["**/*.{ts,tsx}"],
    // `src/test` has no limit: the fake backend is one long list, with a stand-in for each command.
    ignores: ["**/*.test.{ts,tsx}", "src/test/**"],
    rules: {
      // A component or hook that needs more is doing several things.
      "max-lines-per-function": ["error", { max: 100, skipBlankLines: true, skipComments: true }],
    },
  },
  {
    files: ["**/*.test.{ts,tsx}", "src/test/**"],
    rules: { "no-restricted-syntax": ["error", ...testRestrictions] },
  },
  {
    files: ["**/*.test.{ts,tsx}"],
    rules: {
      // A test that needs more checks several things, or has a fixture that wants a builder.
      "max-lines-per-function": ["error", { max: 50, skipBlankLines: true, skipComments: true }],
      "no-restricted-syntax": ["error", ...testRestrictions, backendCalls],
    },
  },
);
