import type { KeyboardEvent } from "react";
import { isCommitKey, isSaveKey, isSendKey } from "./keyboard";

/** The key as React gives it; `isComposing` is while an input method is picking a word. */
const press = (
  key: string,
  fields: { ctrlKey?: boolean; metaKey?: boolean; shiftKey?: boolean } = {},
  isComposing = false,
) =>
  ({
    key,
    ctrlKey: false,
    metaKey: false,
    shiftKey: false,
    ...fields,
    nativeEvent: { isComposing },
  }) as KeyboardEvent;

test.each([
  ["Ctrl+S", true, press("s", { ctrlKey: true })],
  ["⌘S", true, press("s", { metaKey: true })],
  ["S", false, press("s")],
])("%s saves: %s", (_name, expected, event) => {
  expect(isSaveKey(event)).toBe(expected);
});

test.each([
  ["Ctrl+Enter", true, press("Enter", { ctrlKey: true })],
  ["⌘Enter", true, press("Enter", { metaKey: true })],
  ["Enter", false, press("Enter")],
])("%s commits: %s", (_name, expected, event) => {
  expect(isCommitKey(event)).toBe(expected);
});

test.each([
  ["Enter", true, press("Enter")],
  ["Shift+Enter", false, press("Enter", { shiftKey: true })],
  ["Enter in an input method", false, press("Enter", {}, true)],
])("%s sends: %s", (_name, expected, event) => {
  expect(isSendKey(event)).toBe(expected);
});
