import { groupBy, toggled, upsertById } from "./collections";

test("toggling adds what is missing and takes out what is there, in a new set", () => {
  const open = new Set(["a"]);

  expect(toggled(open, "b")).toEqual(new Set(["a", "b"]));
  expect(toggled(open, "a")).toEqual(new Set());
  expect(open).toEqual(new Set(["a"]));
});

test("an item takes the place of the one with its id, or goes at the end, in a new list", () => {
  const list = [
    { id: "a", size: 1 },
    { id: "b", size: 1 },
  ];

  expect(upsertById(list, { id: "a", size: 2 })).toEqual([
    { id: "a", size: 2 },
    { id: "b", size: 1 },
  ]);
  expect(upsertById(list, { id: "c", size: 1 }).map((item) => item.id)).toEqual(["a", "b", "c"]);
  expect(list).toHaveLength(2);
});

test("items are grouped in the order they come", () => {
  const groups = groupBy(["bb", "a", "cc", "d"], (word) => word.length);

  expect([...groups]).toEqual([
    [2, ["bb", "cc"]],
    [1, ["a", "d"]],
  ]);
});
