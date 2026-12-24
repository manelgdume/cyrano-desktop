import type { AgentRunEnd } from "@/ipc/api";
import { describeEnd } from "./runEnd";

test.each<[AgentRunEnd, string]>([
  [{ type: "failed", message: "No key" }, "No key"],
  [{ type: "declined", reason: null }, "The model declined this request."],
  [{ type: "declined", reason: "policy" }, "The model declined this request: policy"],
  [{ type: "step_limit" }, "The agent paused after many steps. Send a message to let it continue."],
  [{ type: "output_limit" }, "The reply reached the output limit. Ask the agent to continue."],
  [{ type: "interrupted" }, "The agent was interrupted. Send a message to let it continue."],
])("a run that ended as %j says why", (end, expected) => {
  expect(describeEnd(end)).toBe(expected);
});

test.each<[AgentRunEnd | null]>([
  [null],
  [{ type: "replied" }],
  [{ type: "ready_for_review" }],
  [{ type: "plan_presented" }],
  [{ type: "stopped" }],
])("a run that ended as %j has nothing to tell", (end) => {
  expect(describeEnd(end)).toBeNull();
});
