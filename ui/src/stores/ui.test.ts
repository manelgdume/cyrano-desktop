import { LEFT_WIDTH, RIGHT_WIDTH, terminalId, terminalTab, useUi, type PanelTab } from "./ui";

const ui = useUi.getState;
const first = terminalTab("t1");

test("a terminal's tab says which one it is of", () => {
  expect(terminalId(terminalTab("t1"))).toBe("t1");
  expect(terminalId("changes")).toBeNull();
});

test("the side columns stay within their widths", () => {
  ui().setLeftWidth(10);
  ui().setRightWidth(5000);
  expect(ui()).toMatchObject({ leftWidth: LEFT_WIDTH.min, rightWidth: RIGHT_WIDTH.max });

  ui().setLeftWidth(300.4);
  expect(ui().leftWidth).toBe(300);
});

test("a tab opens once, and shows the panel", () => {
  useUi.setState({ rightOpen: false });

  ui().openPanelTab("files");
  ui().openPanelTab("changes");
  ui().openPanelTab("files");

  expect(ui()).toMatchObject({ rightOpen: true, panelTabs: ["changes", "files"], panelTab: "files" });
});

test.each<[string, PanelTab, PanelTab, PanelTab | null]>([
  ["the one before it", "files", "files", "changes"],
  ["the next one, from the first", "changes", "changes", "files"],
  ["the same, from another", "files", first, first],
])("closing a tab shows %s", (_what, closed, shown, expected) => {
  useUi.setState({ panelTabs: ["changes", "files", first], panelTab: shown });

  ui().closePanelTab(closed);

  expect(ui().panelTab).toBe(expected);
  expect(ui().panelTabs).not.toContain(closed);
});

test("closing the last tab leaves none", () => {
  ui().closePanelTab("changes");

  expect(ui()).toMatchObject({ panelTabs: [], panelTab: null });
});

test("a session that is gone leaves the screen", () => {
  useUi.setState({ activeId: "s2" });

  ui().forgetSession("s2");

  expect(ui().activeId).toBeNull();
});

test("another session stays on screen when one is gone", () => {
  useUi.setState({ activeId: "s1" });

  ui().forgetSession("s2");

  expect(ui().activeId).toBe("s1");
});

test("a file opens like the one before, and as a diff at first", () => {
  ui().openFile("a.ts");
  expect(ui().file).toEqual({ path: "a.ts", mode: "diff" });

  ui().openFile("b.ts", "edit");
  ui().openFile("c.ts");
  expect(ui().file).toEqual({ path: "c.ts", mode: "edit" });
});

test("the landing keeps the project it had unless told another", () => {
  useUi.setState({ page: "inbox", activeId: "s1" });
  ui().goHome("p1");

  ui().goHome();

  expect(ui()).toMatchObject({ page: "main", activeId: null, homeProjectId: "p1" });
});

test("where the user was is kept, and what was open for a moment is not", () => {
  useUi.setState({ activeId: "s1", modal: "settings", page: "plugins", deleteId: "s1" });

  const kept = JSON.parse(localStorage.getItem("cyrano-ui")!).state;

  expect(kept).toMatchObject({ activeId: "s1", panelTabs: ["changes"] });
  for (const passing of ["modal", "page", "deleteId", "file", "rewind"])
    expect(kept).not.toHaveProperty(passing);
});
