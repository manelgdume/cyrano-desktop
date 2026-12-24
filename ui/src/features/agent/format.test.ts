import { opus } from "@/test/fakeBackend";
import { modelLabel, prettyModelId, relativeTime, seconds, shortPath } from "./format";

const NOW = Date.parse("2026-01-10T12:00:00Z");
const MINUTE = 60;
const HOUR = 60 * MINUTE;

test.each([
  [44, "now"],
  [45, "1 min ago"],
  [59 * MINUTE, "59 min ago"],
  [HOUR, "1 h ago"],
  [23 * HOUR, "23 h ago"],
  [24 * HOUR, "yesterday"],
  [72 * HOUR, "3 days ago"],
  // The clocks don't agree.
  [-HOUR, "now"],
])("%i seconds before reads “%s”", (elapsed, expected) => {
  expect(relativeTime(new Date(NOW - elapsed * 1000).toISOString(), NOW)).toBe(expected);
});

test("a time that is not one says nothing", () => {
  expect(relativeTime("")).toBe("");
});

test.each([
  [null, "Default model"],
  [opus.key, "Opus 5.5"],
  ["anthropic/claude-sonnet-5", "Sonnet 5"],
  ["openrouter/meta/llama-4", "meta/llama-4"],
  ["qwen3", "qwen3"],
])("the model %s is called %s", (key, expected) => {
  expect(modelLabel(key, [opus])).toBe(expected);
});

test.each([
  ["claude-opus-5-5", "Opus 5.5"],
  ["claude-haiku-4", "Haiku 4"],
  ["claude-opus-5-5-preview", "claude-opus-5-5-preview"],
])("the model id %s reads %s", (id, expected) => {
  expect(prettyModelId(id)).toBe(expected);
});

test.each([
  [200, "1 s"],
  [59_400, "59 s"],
  [59_600, "1 min 0 s"],
  [125_000, "2 min 5 s"],
])("%i ms are %s", (ms, expected) => {
  expect(seconds(ms)).toBe(expected);
});

test.each([
  ["src/app/main.ts", { name: "main.ts", dir: "src/app" }],
  ["C:\\code\\main.ts", { name: "main.ts", dir: "C:/code" }],
  ["main.ts", { name: "main.ts", dir: "" }],
])("the path %s is split in its name and folder", (path, expected) => {
  expect(shortPath(path)).toEqual(expected);
});
