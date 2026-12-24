import { fileChange } from "@/test/fakeBackend";
import { defaultMessage } from "./commitMessage";

const staged = fileChange("src/a.ts", { staged: true });
const unstaged = fileChange("src/b.ts");

test.each([
  ["what is staged", [staged, unstaged], {}, "Update a.ts"],
  ["everything when asked to", [staged, unstaged], { all: true }, "Update a.ts, b.ts"],
  ["everything when nothing is staged", [unstaged], {}, "Update b.ts"],
])("a commit without a message names %s", (_what, changes, options, expected) => {
  expect(defaultMessage(changes, options)).toBe(expected);
});

test("a file with a staged part and another that is not is named once, and long lists are cut", () => {
  const changes = [staged, ...["src/a.ts", "b.ts", "c.ts", "d.ts"].map((path) => fileChange(path))];

  expect(defaultMessage(changes, { all: true })).toBe("Update a.ts, b.ts, c.ts and 1 more");
});
