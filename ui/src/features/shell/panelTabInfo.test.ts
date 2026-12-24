import { terminalTab } from "@/stores/ui";
import { terminal } from "@/test/fakeBackend";
import { describeTab, terminalOf } from "./panelTabInfo";

const logs = terminal({ id: "t1", title: "Logs" });

test("a terminal's tab is called like it, once it is loaded", () => {
  expect(describeTab(terminalTab("t1"), [logs]).name).toBe("Logs");
  expect(describeTab(terminalTab("t1")).name).toBe("Terminal");
  expect(describeTab("output").name).toBe("Git output");
});

test("only the tab of a terminal has one", () => {
  expect(terminalOf(terminalTab("t1"), [logs])).toBe(logs);
  expect(terminalOf("files", [logs])).toBeUndefined();
  expect(terminalOf(null, [logs])).toBeUndefined();
});
