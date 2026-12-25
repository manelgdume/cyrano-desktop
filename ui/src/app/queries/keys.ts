import type { AgentMode, PermissionMode, UsagePeriod } from "@/ipc/api";

/** `null` session = the project root (no worktree). */
export type Scope = { projectId: string; sessionId: string | null };

/** The models offered in the picker, or also the ones hidden from it. */
export type ModelSet = "offered" | "all";

export const keys = {
  appInfo: ["appInfo"] as const,
  projects: ["projects"] as const,
  sessions: ["sessions"] as const,
  terminals: ["terminals"] as const,
  settings: ["settings"] as const,
  inbox: ["inbox"] as const,
  history: (sessionId: string) => ["history", sessionId] as const,
  /** What rewinding to that prompt would do to the files. */
  rewindFiles: (sessionId: string, messageId: string) => ["rewindFiles", sessionId, messageId] as const,
  providers: ["providers"] as const,
  /** Prefix of every list of models. */
  allModels: ["models"] as const,
  models: (which: ModelSet) => ["models", which] as const,
  rules: ["rules"] as const,
  usage: (period: UsagePeriod) => ["usage", period] as const,
  permissionModes: ["permissionModes"] as const,
  /** Everything git for one project; `changes_updated` invalidates this prefix. */
  git: (projectId: string) => ["git", projectId] as const,
  changes: (scope: Scope) => ["git", scope.projectId, scope.sessionId, "changes"] as const,
  graph: (scope: Scope) => ["git", scope.projectId, scope.sessionId, "graph"] as const,
  branches: (projectId: string) => ["git", projectId, "branches"] as const,
  stashes: (scope: Scope) => ["git", scope.projectId, scope.sessionId, "stashes"] as const,
  files: (scope: Scope) => ["git", scope.projectId, scope.sessionId, "files"] as const,
  /** The files of a branch other than the one checked out there. */
  branchFiles: (scope: Scope, branch: string) =>
    ["git", scope.projectId, scope.sessionId, "branchFiles", branch] as const,
  branchFile: (scope: Scope, branch: string, path: string) =>
    ["git", scope.projectId, scope.sessionId, "branchFile", branch, path] as const,
  fileView: (scope: Scope, path: string) => ["git", scope.projectId, scope.sessionId, "file", path] as const,
  pr: (scope: Scope) => ["git", scope.projectId, scope.sessionId, "pr"] as const,
  workdir: (scope: Scope) => ["git", scope.projectId, scope.sessionId, "workdir"] as const,
  /** For a git query that is off, with no project (or file) to ask about. */
  noGit: (...what: string[]) => ["git", "none", ...what] as const,
  /** The commands git ran, for every project. */
  gitOutput: ["gitOutput"] as const,
  /** The mutation that adds a project, whichever button started it. */
  addProject: ["addProject"] as const,
  plugins: ["plugins"] as const,
  /** The plugins the app suggests. */
  catalog: ["catalog"] as const,
  registry: (search: string | null) => ["registry", search] as const,
  search: (query: string) => ["search", query] as const,
  attachment: (sessionId: string, attachmentId: string) => ["attachment", sessionId, attachmentId] as const,
  /** What a mode is described with: its saved prompt and the permissions change the answer. */
  agentMode: (mode: AgentMode, prompt: string | null, permissionMode: PermissionMode) =>
    ["agentMode", mode, prompt, permissionMode] as const,
};
