import { joinPath } from "./paths";

test.each([
  ["C:\\code\\app\\", "C:\\code\\app\\src\\main.ts"],
  ["/code/app", "/code/app/src/main.ts"],
])("a path inside %s is written the way the folder is", (folder, expected) => {
  expect(joinPath(folder, "src/main.ts")).toBe(expected);
});
