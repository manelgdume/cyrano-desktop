import { fileChange } from "@/test/fakeBackend";
import { countFiles, sortChanges, treeRows } from "./changeRows";

const changes = [
  fileChange("src/b.ts"),
  fileChange("readme.md", { kind: "U" }),
  fileChange("src/app/deep/a.ts", { kind: "!" }),
  fileChange("src/app/deep/z.ts", { kind: "D" }),
];

test.each([
  ["path", ["readme.md", "src/app/deep/a.ts", "src/app/deep/z.ts", "src/b.ts"]],
  ["name", ["src/app/deep/a.ts", "src/b.ts", "readme.md", "src/app/deep/z.ts"]],
  ["status", ["src/app/deep/a.ts", "src/b.ts", "readme.md", "src/app/deep/z.ts"]],
] as const)("changes are sorted by %s", (sort, expected) => {
  expect(sortChanges(changes, sort).map((change) => change.path)).toEqual(expected);
});

/** The rows with those folders closed, as they read. */
const rows = (...closed: string[]) =>
  treeRows(changes, new Set(closed)).map((row) => {
    const name = row.type === "folder" ? `${row.name}/ (${row.files.length})` : row.change.path;
    return `${"  ".repeat(row.depth)}${name}`;
  });

test("a tree joins the folders with a single folder inside", () => {
  expect(rows()).toEqual([
    "src/ (3)",
    "  app/deep/ (2)",
    "    src/app/deep/a.ts",
    "    src/app/deep/z.ts",
    "  src/b.ts",
    "readme.md",
  ]);
});

test("a tree leaves out what is in a closed folder", () => {
  expect(rows("src/app/deep")).toEqual(["src/ (3)", "  app/deep/ (2)", "  src/b.ts", "readme.md"]);
});

test("a file with a staged part and another that is not counts once", () => {
  expect(countFiles([fileChange("a.ts", { staged: true }), fileChange("a.ts"), fileChange("b.ts")])).toBe(2);
  expect(countFiles(undefined)).toBe(0);
});
