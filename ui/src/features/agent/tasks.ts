import { asString, field, type Json, type Message, type ToolCall } from "@/ipc/api";
import { hasPrompt } from "./feedItems";
import { UPDATE_TASKS } from "./tools";

/** A step of the agent's work. */
export interface AgentTask {
  content: string;
  status: "pending" | "in_progress" | "done";
}

/** The steps of what the user asked last, as the agent told them last. */
export function currentTasks(messages: Message[], toolCalls: ToolCall[]): AgentTask[] {
  const callById = new Map(toolCalls.map((call) => [call.toolUseId, call]));
  for (const message of [...messages].reverse()) {
    if (hasPrompt(message)) return [];
    for (const block of [...message.blocks].reverse()) {
      if (block.type !== "tool_use" || block.name !== UPDATE_TASKS) continue;
      const tasks = readTasks(callById.get(block.id)?.meta ?? null);
      if (tasks) return tasks;
    }
  }
  return [];
}

/** `null` when the call failed or has not run. */
export function readTasks(meta: Json): AgentTask[] | null {
  const tasks = field(meta, "tasks");
  if (!Array.isArray(tasks)) return null;
  return tasks.map((task) => ({
    content: asString(field(task, "content")) ?? "",
    status: readStatus(asString(field(task, "status"))),
  }));
}

function readStatus(status: string | undefined): AgentTask["status"] {
  return status === "done" || status === "in_progress" ? status : "pending";
}

export const countDone = (tasks: AgentTask[]) => tasks.filter((task) => task.status === "done").length;
