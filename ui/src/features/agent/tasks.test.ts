import type { Message, ToolCall } from "@/ipc/api";
import { prompt, reply, toolCall, toolUse } from "@/test/fakeBackend";
import { currentTasks } from "./tasks";

const update = (id: string, ...contents: string[]) =>
  toolCall({
    id,
    name: "update_tasks",
    kind: "tasks",
    meta: { tasks: contents.map((content) => ({ content, status: "pending" })) },
  });

const asked = [prompt("u1", "Fix it"), reply("a1", toolUse("t1", "update_tasks"))];

test.each<[string, Message[], ToolCall[], string[]]>([
  ["the last ones told", [reply("a2", toolUse("t2", "update_tasks"))], [update("t2", "New")], ["New"]],
  ["the ones before a call that failed", [reply("a2", toolUse("t2", "update_tasks"))], [], ["Old"]],
  ["none once something else is asked", [prompt("u2", "Now this")], [], []],
])("the tasks are %s", (_what, after, calls, expected) => {
  const tasks = currentTasks([...asked, ...after], [update("t1", "Old"), ...calls]);

  expect(tasks.map((task) => task.content)).toEqual(expected);
});
