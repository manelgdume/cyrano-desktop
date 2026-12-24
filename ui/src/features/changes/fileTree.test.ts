import { buildTree, visibleRows } from "./fileTree";

const PATHS = ["src/app/main.ts", "README.md", "src/lib.ts", "docs/guide.md"];

const rows = (...open: string[]) =>
  visibleRows(buildTree(PATHS), (path) => open.includes(path)).map(
    ({ node, depth }) => `${depth} ${node.path}${node.children ? "/" : ""}`,
  );

test("folders come first, closed until they are opened", () => {
  expect(rows()).toEqual(["0 docs/", "0 src/", "0 README.md"]);
});

test("an open folder shows what is in it, one level deeper", () => {
  expect(rows("src")).toEqual(["0 docs/", "0 src/", "1 src/app/", "1 src/lib.ts", "0 README.md"]);
});

test("a folder open inside a closed one stays out of sight", () => {
  expect(rows("src/app")).toEqual(rows());
});
