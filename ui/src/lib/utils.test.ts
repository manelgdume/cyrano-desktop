import { cn } from "./utils";

test.each([
  ["text-sm text-2xs", "text-2xs"],
  ["shadow-popover shadow-dialog", "shadow-dialog"],
  ["max-w-page max-w-dialog", "max-w-dialog"],
  // A size and a color are not the same thing.
  ["text-title text-foreground", "text-title text-foreground"],
])("of the classes %s it keeps %s, with the app's own scales", (classes, expected) => {
  expect(cn(classes)).toBe(expected);
});
