import { formatBytes, formatTokens } from "./format";

test.each([
  [0, "0 B"],
  [1023, "1023 B"],
  [1024, "1 KB"],
  [46_000, "45 KB"],
  [1024 * 1024, "1 MB"],
  [3.21 * 1024 * 1024, "3.2 MB"],
])("%i bytes are %s", (bytes, expected) => {
  expect(formatBytes(bytes)).toBe(expected);
});

test.each([
  [999, "999"],
  [1_000, "1K"],
  [199_600, "200K"],
  [1_000_000, "1M"],
  [1_048_576, "1.05M"],
])("%i tokens are %s", (tokens, expected) => {
  expect(formatTokens(tokens)).toBe(expected);
});
