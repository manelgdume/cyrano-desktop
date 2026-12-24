import { render, screen } from "@testing-library/react";
import { DiffView, toHunks } from "./diff-view";

const added = (text: string) => ({ kind: "added" as const, oldLine: null, newLine: 1, text });

test.each([
  ["the backend's", { kind: "removed", oldLine: 3, newLine: null, text: "old" }],
  ["a tool's", { kind: "Removed", old_line: 3, new_line: null, text: "old" }],
])("hunks are read written in %s way", (_whose, line) => {
  expect(toHunks([{ header: "@@ -3 +3 @@", lines: [line] }])).toEqual([
    { header: "@@ -3 +3 @@", lines: [{ kind: "removed", oldLine: 3, newLine: null, text: "old" }] },
  ]);
});

test.each([
  ["nothing", undefined, []],
  ["something else", { hunks: [] }, []],
  ["a hunk without lines", ["?", {}], [{ header: "", lines: [] }]],
  [
    "a line without fields",
    [{ lines: [null, {}] }],
    [{ header: "", lines: [{ kind: "context", oldLine: null, newLine: null, text: "" }] }],
  ],
])("from %s it takes what it can", (_what, json, expected) => {
  expect(toHunks(json)).toEqual(expected);
});

test("a long diff is cut, saying how much is left", () => {
  const hunks = [
    { header: "", lines: [added("one"), added("two")] },
    { header: "", lines: [added("three"), added("four")] },
  ];

  render(<DiffView hunks={hunks} maxLines={3} />);

  expect(screen.getByText("+ three")).toBeInTheDocument();
  expect(screen.queryByText("+ four")).not.toBeInTheDocument();
  expect(screen.getByText("… 1 more lines")).toBeInTheDocument();
});
