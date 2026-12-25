/** What a call does, as the backend says with each one. */
export type ToolKind =
  | "read"
  | "list"
  | "search"
  | "edit"
  | "write"
  | "bash"
  | "command"
  | "plan"
  | "agent"
  | "skill"
  | "tasks"
  | "mcp";

/** The built-in tools treated apart, by the name the model calls them. */
export const GREP = "grep";
export const PRESENT_PLAN = "present_plan";
export const STOP_COMMAND = "stop_command";
export const UPDATE_TASKS = "update_tasks";

const KIND_BY_NAME: Record<string, ToolKind> = {
  read_file: "read",
  list_dir: "list",
  glob: "search",
  [GREP]: "search",
  edit_file: "edit",
  write_file: "write",
  bash: "bash",
  read_command_output: "command",
  [STOP_COMMAND]: "command",
  [PRESENT_PLAN]: "plan",
  spawn_agent: "agent",
  use_skill: "skill",
  [UPDATE_TASKS]: "tasks",
};

/** What the tool does, before the backend says it. Any other comes from a plugin. */
export const kindOfTool = (name: string): ToolKind => KIND_BY_NAME[name] ?? "mcp";
