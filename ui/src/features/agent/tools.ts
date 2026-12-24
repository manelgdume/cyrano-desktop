/** What a call does, as the backend says with each one. */
export type ToolKind =
  "read" | "list" | "search" | "edit" | "write" | "bash" | "plan" | "agent" | "skill" | "mcp";

/** The built-in tools treated apart, by the name the model calls them. */
export const GREP = "grep";
export const PRESENT_PLAN = "present_plan";

const KIND_BY_NAME: Record<string, ToolKind> = {
  read_file: "read",
  list_dir: "list",
  glob: "search",
  [GREP]: "search",
  edit_file: "edit",
  write_file: "write",
  bash: "bash",
  [PRESENT_PLAN]: "plan",
  spawn_agent: "agent",
  use_skill: "skill",
};

/** What the tool does, before the backend says it. Any other comes from a plugin. */
export const kindOfTool = (name: string): ToolKind => KIND_BY_NAME[name] ?? "mcp";
