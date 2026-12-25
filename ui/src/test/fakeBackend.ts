// In-memory stand-in for the Rust commands, shaped like the generated `commands` object.
import type { UpdateSessionCommandRequest_Deserialize as UpdateSession } from "@/ipc/bindings";
import { applyPatch } from "@/app/queries/settings";
import { applyChange, changeTo } from "@/ipc/change";
import { noUsage } from "./usage";
import type {
  AgentRun,
  Attachment,
  Block,
  Branch,
  CatalogEntry,
  Change,
  FileChange,
  Json,
  Message,
  Model,
  Plugin,
  Project,
  Provider,
  RepoStatus,
  Session,
  SessionHistory,
  SessionOverview,
  Settings,
  SettingsPatch,
  Stash,
  StoredSession,
  Terminal,
  ToolCall,
  ToolSpec,
  Worktree,
} from "@/ipc/api";

type Commands = typeof import("@/ipc/bindings").commands;
/** One stand-in per generated command, typed like it: a command added, or a request or
 *  response changed, in Rust fails to compile here instead of at run time. */
type FakeCommands = { [K in keyof Commands]: (...args: Parameters<Commands[K]>) => ReturnType<Commands[K]> };

const tool = (spec: ToolSpec) => spec;

/** Reads a change like the backend: a plain value is rejected, and setting a blank one resets. */
function readChange<T extends string | number>(change: Change<T> | null | undefined) {
  if (change == null) return undefined;
  const isReset = change.type === "reset";
  const isSet = change.type === "set" && change.value != null;
  if (!isReset && !isSet) throw new Error(`fake backend: not a change: ${JSON.stringify(change)}`);
  return changeTo(isSet && change.value ? change.value : null);
}

/** How the backend stores a file sent with that name. */
function sentAs(name: string): Pick<Attachment, "kind" | "mediaType"> {
  if (/\.(png|jpg)$/.test(name)) return { kind: "image", mediaType: "image/png" };
  if (/\.pdf$/.test(name)) return { kind: "document", mediaType: "application/pdf" };
  return { kind: "document", mediaType: "text/plain" };
}

/** For commands no test drives yet. */
const unsupported = (name: string) => () =>
  Promise.reject(new Error(`fake backend: ${name} not implemented`));

export interface FakeBackend {
  projects: Project[];
  /** Each with how its last run is; `overview` takes them apart. */
  sessions: Session[];
  terminals: Terminal[];
  settings: Settings;
  providers: Provider[];
  models: Model[];
  histories: Record<string, SessionHistory>;
  status: RepoStatus | null;
  branches: Branch[];
  stashes: Stash[];
  remotes: { name: string; url: string }[];
  tags: { name: string; summary: string }[];
  worktrees: Worktree[];
  /** Contents of the files sent, in base64, by attachment id. */
  files: Record<string, string>;
  keys: Record<string, string>;
  calls: { name: string; args: unknown[] }[];
  commands: Record<string, (...args: never[]) => Promise<unknown>>;
}

export const defaultSettings: Settings = {
  profileName: null,
  theme: "dark",
  language: "en",
  permissionMode: "allowlist",
  agentModes: {
    ask: { prompt: null },
    agent: { prompt: null },
    plan: { prompt: null },
  },
  maxParallelAgents: 4,
  worktreePerAgent: true,
  defaultModel: "anthropic/claude-opus-5-5",
  effort: "high",
  hiddenModels: [],
  localServers: [
    { id: "ollama", label: "Ollama", baseUrl: "http://localhost:11434/v1", enabled: true },
    { id: "lmstudio", label: "LM Studio", baseUrl: "http://localhost:1234/v1", enabled: true },
  ],
  customEndpoints: [],
};

export const opus: Model = {
  key: "anthropic/claude-opus-5-5",
  provider: "anthropic",
  modelId: "claude-opus-5-5",
  label: "Opus 5.5",
  contextWindow: 1_000_000,
  inputs: { images: true, pdfs: true, videos: false },
  local: false,
  efforts: ["low", "medium", "high", "xhigh", "max"],
  fast: true,
  compaction: [100_000, 200_000, 400_000, 800_000],
};

const cloud = (
  id: string,
  label: string,
  keyPlaceholder: string,
  speedHint: string | null = null,
): Provider => ({
  id,
  label,
  kind: id,
  baseUrl: null,
  needsKey: true,
  local: false,
  hasKey: false,
  hint: `${label} models`,
  keyPlaceholder,
  speedHint,
});

export function createFakeBackend(
  seed: Partial<
    Pick<
      FakeBackend,
      "projects" | "sessions" | "terminals" | "settings" | "models" | "histories" | "status" | "branches"
    >
  > = {},
) {
  let created = 0;
  /** Unlike those the tests write (`s1`, `p1`), which are there before. */
  const newId = (prefix: string) => `${prefix}-new${++created}`;
  const db: FakeBackend = {
    projects: seed.projects ?? [],
    sessions: seed.sessions ?? [],
    terminals: seed.terminals ?? [],
    settings: seed.settings ?? { ...defaultSettings },
    providers: [
      cloud("anthropic", "Anthropic", "sk-ant-…", "Up to 2.5× faster output, at twice the price"),
      cloud("openai", "OpenAI", "sk-…", "Priority processing, at twice the price"),
      cloud("google", "Google Gemini", "AIza…"),
      cloud("openrouter", "OpenRouter", "sk-or-…"),
    ],
    models: seed.models ?? [opus],
    histories: seed.histories ?? {},
    status: seed.status ?? null,
    branches: seed.branches ?? [],
    stashes: [],
    remotes: [{ name: "origin", url: "https://example.com/api.git" }],
    tags: [],
    worktrees: [],
    files: {},
    keys: {},
    calls: [],
    commands: {},
  };
  const history = (sessionId: string) =>
    (db.histories[sessionId] ??= { messages: [], toolCalls: [], pending: [] });
  /** Copies, as they come over IPC: the UI would not notice a change in the ones it has. */
  const sessionsWhere = (keep: (entry: Session) => boolean) => db.sessions.filter(keep).map(overview);
  const now = () => new Date().toISOString();
  const impl: FakeCommands = {
    getAppInfoCommand: async () => ({ name: "Cyrano", version: "0.1.0", license: "MIT" }),
    listProjectsCommand: async () => ({ projects: [...db.projects] }),
    createProjectCommand: async ({ path }: { path: string }) => {
      const project: Project = {
        id: newId("p"),
        name: path.split(/[\\/]/).pop()!,
        rootPath: path,
        createdAt: "",
      };
      db.projects.push(project);
      return { project };
    },
    listSessionsCommand: async () => ({ sessions: sessionsWhere(() => true) }),
    listInboxCommand: async () => ({
      sessions: sessionsWhere((entry) => ["needs_permission", "waiting_user", "done"].includes(entry.status)),
    }),
    searchSessionsCommand: async ({ query }: { query: string }) => ({
      sessions: sessionsWhere((entry) => entry.title.toLowerCase().includes(query.toLowerCase())),
    }),
    startAgentSessionCommand: async ({ projectId, title, baseBranch }) => {
      // Like the backend: a new session starts on the default model.
      const target = session({
        id: newId("s"),
        projectId,
        title: title ?? "New agent",
        model: db.settings.defaultModel ?? null,
        baseBranch: baseBranch ?? null,
      });
      db.sessions.push(target);
      return { session: toStored(target) };
    },
    updateSessionCommand: async ({ sessionId, ...changes }: UpdateSession) => {
      const stored = db.sessions.find((session) => session.id === sessionId)!;
      const next: Session = {
        ...stored,
        title: changes.title || stored.title,
        model: applyChange(stored.model, readChange(changes.model)),
        agentMode: changes.agentMode ?? stored.agentMode,
        effort: applyChange(stored.effort, readChange(changes.effort)),
        fast: changes.fast ?? stored.fast,
        compactAt: applyChange(stored.compactAt, readChange(changes.compactAt)),
        baseBranch: applyChange(stored.baseBranch, readChange(changes.baseBranch)),
      };
      return { session: toStored(Object.assign(stored, next)) };
    },
    archiveSessionCommand: async ({ sessionId }: { sessionId: string }) => {
      db.sessions = db.sessions.filter((entry) => entry.id !== sessionId);
      return null;
    },
    deleteProjectCommand: async ({ projectId }: { projectId: string }) => {
      db.projects = db.projects.filter((project) => project.id !== projectId);
      db.sessions = db.sessions.filter((entry) => entry.projectId !== projectId);
      db.terminals = db.terminals.filter((entry) => entry.projectId !== projectId);
      return null;
    },
    deleteSessionCommand: async ({ sessionId }: { sessionId: string }) => {
      const target = db.sessions.find((candidate) => candidate.id === sessionId);
      db.sessions = db.sessions.filter((candidate) => candidate !== target);
      db.terminals = db.terminals.filter((terminal) => terminal.cwd !== target?.worktreePath);
      return null;
    },
    getSessionHistoryCommand: async ({ sessionId }: { sessionId: string }) =>
      structuredClone(history(sessionId)),
    listRewindFilesCommand: async () => ({ restored: ["src/cache.ts"], editedByOthers: [] }),
    rewindSessionCommand: async ({ sessionId, messageId }: { sessionId: string; messageId: string }) => {
      const target = db.sessions.find((candidate) => candidate.id === sessionId)!;
      const past = history(sessionId);
      const index = past.messages.findIndex((message) => message.id === messageId);
      const prompt = past.messages[index]!.blocks.map((block) =>
        block.type === "text" ? block.text : "",
      ).join("");
      past.messages = past.messages.slice(0, index);
      Object.assign(target, { status: index ? "done" : "new", end: null });
      return { session: toStored(target), prompt, filesRestored: true };
    },
    forkSessionCommand: async ({
      sessionId,
      messageId,
    }: {
      sessionId: string;
      messageId?: string | null;
    }) => {
      const original = db.sessions.find((candidate) => candidate.id === sessionId)!;
      const past = history(sessionId);
      const index = messageId
        ? past.messages.findIndex((message) => message.id === messageId)
        : past.messages.length;
      const target = session({
        ...original,
        id: newId("fork"),
        branch: `${original.branch}-fork`,
        title: `${original.title} (fork)`,
        worktreePath: null,
        status: index ? "waiting_user" : "new",
      });
      db.sessions.push(target);
      db.histories[target.id] = {
        messages: past.messages.slice(0, index).map((message) => ({ ...message, sessionId: target.id })),
        toolCalls: [],
        pending: [],
      };
      const prompt = messageId
        ? past.messages[index]!.blocks.map((block) => (block.type === "text" ? block.text : "")).join("")
        : null;
      return { session: toStored(target), prompt, filesCopied: true };
    },
    getAttachmentCommand: async ({ attachmentId }: { sessionId: string; attachmentId: string }) => {
      const data = db.files[attachmentId];
      if (data === undefined) throw { kind: "invalid_input", message: "its file is gone" };
      return { data };
    },
    sendMessageCommand: async ({
      sessionId,
      text,
      attachments = [],
    }: {
      sessionId: string;
      text: string;
      attachments?: { name: string; data: string }[];
    }) => {
      const target = db.sessions.find((candidate) => candidate.id === sessionId)!;
      if (target.title === "New agent") target.title = text.split("\n")[0]!.slice(0, 60);
      Object.assign(target, { status: "running", end: null });
      const blocks: Message["blocks"] = attachments.map(({ name, data }) => {
        const id = newId("f");
        db.files[id] = data;
        const { kind, mediaType } = sentAs(name);
        return { type: "attachment", attachment: { id, name, kind, mediaType, size: atob(data).length } };
      });
      if (text) blocks.push({ type: "text", text });
      const message: Message = {
        id: newId("m"),
        sessionId,
        role: "user",
        blocks,
        model: null,
        createdAt: now(),
      };
      history(sessionId).messages.push(message);
      return { message };
    },
    stopSessionCommand: async ({ sessionId }: { sessionId: string }) => {
      const target = db.sessions.find((candidate) => candidate.id === sessionId);
      if (target) Object.assign(target, { status: "stopped", end: { type: "stopped" } });
      return { stopped: true };
    },
    stopAllSessionsCommand: async () => {
      let stopped = 0;
      for (const entry of db.sessions) {
        if (!["running", "queued", "needs_permission"].includes(entry.status)) continue;
        Object.assign(entry, { status: "stopped", end: { type: "stopped" } });
        stopped++;
      }
      return { stopped };
    },
    resolvePermissionCommand: async () => null,
    getSettingsCommand: async () => ({ settings: { ...db.settings } }),
    updateSettingsCommand: async ({ patch }: { patch: SettingsPatch }) => {
      const settings = applyPatch(db.settings, {
        ...patch,
        profileName: readChange(patch.profileName),
        defaultModel: readChange(patch.defaultModel),
      });
      db.settings = { ...settings, profileName: settings.profileName?.trim() || null };
      return { settings: { ...db.settings } };
    },
    listPermissionModesCommand: async () => ({
      modes: [
        {
          mode: "always_ask",
          label: "Always ask",
          description:
            "Every edit, command and plugin tool waits for your approval, even if it is on the allowlist.",
          instructions: "",
          risky: false,
        },
        {
          mode: "allowlist",
          label: "Ask unless allowed",
          description: "Asks for anything that is not on the allowlist. “Always allow” on a request adds it.",
          instructions: "",
          risky: false,
        },
        {
          mode: "never_ask",
          label: "Never ask",
          description:
            "Agents edit, run commands and use plugin tools without asking. Use it only where changes are easy to undo.",
          instructions: "",
          risky: true,
        },
      ],
    }),
    listProvidersCommand: async () => ({
      providers: db.providers.map((provider) => ({ ...provider, hasKey: !!db.keys[provider.id] })),
    }),
    saveProviderKeyCommand: async ({ providerId, key }: { providerId: string; key: string }) => {
      db.keys[providerId] = key;
      return null;
    },
    deleteProviderKeyCommand: async ({ providerId }: { providerId: string }) => {
      delete db.keys[providerId];
      return null;
    },
    testProviderCommand: async () => null,
    listModelsCommand: async () => ({ models: [...db.models] }),
    scanLocalServersCommand: async () => ({ servers: [] }),
    listPermissionRulesCommand: async () => ({ rules: [] }),
    getUsageCommand: async () => noUsage,
    describeAgentModeCommand: async ({ agentMode }: { agentMode: "ask" | "agent" | "plan" }) => ({
      defaultPrompt: `You are Cyrano in {{project}}.\n\n## Mode: ${agentMode}`,
      variables: [
        { placeholder: "{{project}}", description: "Name of the project the session works in." },
        { placeholder: "{{branch}}", description: "Git branch of the session." },
      ],
      tools: [
        tool({
          name: "read_file",
          description: "Read a text file.",
          kind: "read",
          inputSchema: { type: "object", properties: { path: { type: "string" } }, required: ["path"] },
        }),
        ...(agentMode === "agent"
          ? [
              tool({
                name: "edit_file",
                description: "Edit a file.",
                kind: "edit",
                inputSchema: { type: "object" },
              }),
            ]
          : []),
        tool({
          name: "mcp__github__list_issues",
          description: "[GitHub] List issues",
          kind: "mcp",
          inputSchema: { type: "object" },
        }),
      ],
    }),
    getChangesCommand: async () => ({ status: db.status ? structuredClone(db.status) : null }),
    getGraphCommand: async () => ({ commits: [] }),
    listBranchesCommand: async () => ({ branches: structuredClone(db.branches) }),
    listFilesCommand: async () => ({ files: [] }),
    listBranchFilesCommand: async () => ({ files: [] }),
    getPullRequestCommand: async () => ({ pullRequest: null }),
    getWorkdirCommand: async () => ({ dir: "/code" }),
    changeFilesCommand: async () => ({ status: db.status! }),
    commitChangesCommand: async ({ message }: { message: string }) => ({
      commit: { id: "c1", shortId: "c1", summary: message, author: "me", time: now(), parents: [], refs: [] },
      pushError: null,
    }),
    openTerminalCommand: async ({ projectId }: { projectId: string }) => {
      const target = terminal({ id: newId("t"), projectId, title: `Terminal ${created}` });
      db.terminals.push(target);
      return { terminal: target };
    },
    listTerminalsCommand: async () => ({ terminals: structuredClone(db.terminals) }),
    closeTerminalCommand: async ({ terminalId }: { terminalId: string }) => {
      db.terminals = db.terminals.filter((entry) => entry.id !== terminalId);
      return null;
    },
    listPluginsCommand: async () => ({ plugins: [] }),
    listCatalogCommand: async () => ({ entries: [], skills: [] }),
    searchRegistryCommand: async () => ({ entries: [], nextCursor: null }),
    createCustomEndpointCommand: unsupported("createCustomEndpointCommand"),
    deleteCustomEndpointCommand: unsupported("deleteCustomEndpointCommand"),
    deletePermissionRuleCommand: unsupported("deletePermissionRuleCommand"),
    getFileViewCommand: unsupported("getFileViewCommand"),
    getBranchFileCommand: unsupported("getBranchFileCommand"),
    saveFileCommand: unsupported("saveFileCommand"),
    syncBranchCommand: async () => ({ status: db.status! }),
    undoCommitCommand: async () => ({ message: "the undone message", status: db.status! }),
    listStashesCommand: async () => ({ stashes: [...db.stashes] }),
    changeStashCommand: async ({ action }) => {
      if (action.type === "save") {
        db.stashes.unshift({
          id: newId("st"),
          message: `On main: ${action.message ?? "wip"}`,
          time: now(),
        });
        db.status = { ...db.status!, changes: [] };
      } else if (action.type === "clear") db.stashes = [];
      else if (action.type !== "apply") db.stashes = db.stashes.filter((stash) => stash.id !== action.id);
      return { status: db.status!, stashes: [...db.stashes] };
    },
    switchBranchCommand: async ({ branch }) => {
      db.status = { ...db.status!, branch };
      return { status: db.status };
    },
    changeBranchCommand: async ({ action }) => {
      // Like git: a branch with commits of its own needs `force`.
      const kept = action.type === "delete" && !action.force && action.branch.includes("unmerged");
      if (action.type === "delete" && !kept)
        db.branches = db.branches.filter((branch) => branch.name !== action.branch);
      if (action.type === "rename") db.status = { ...db.status!, branch: action.name };
      return { status: db.status!, kept };
    },
    resolveOperationCommand: async () => {
      db.status = { ...db.status!, operation: null };
      return { status: db.status };
    },
    listRemotesCommand: async () => ({ remotes: [...db.remotes] }),
    changeRemoteCommand: async ({ action }) => {
      if (action.type === "add") db.remotes.push({ name: action.name, url: action.url });
      else db.remotes = db.remotes.filter((remote) => remote.name !== action.name);
      return { remotes: [...db.remotes], fetchError: null };
    },
    listTagsCommand: async () => ({ tags: [...db.tags] }),
    changeTagCommand: async ({ action }) => {
      if (action.type === "create") db.tags.unshift({ name: action.name, summary: action.message ?? "" });
      if (action.type === "delete") db.tags = db.tags.filter((tag) => tag.name !== action.name);
      return { tags: [...db.tags] };
    },
    listWorktreesCommand: async () => ({ worktrees: [...db.worktrees] }),
    changeWorktreeCommand: async ({ action }) => {
      const kept = action.type === "delete" && !action.force && action.path.includes("dirty");
      if (action.type === "create")
        db.worktrees.push({ path: action.path, branch: action.branch, main: false, sessionId: null });
      else if (!kept) db.worktrees = db.worktrees.filter((worktree) => worktree.path !== action.path);
      return { worktrees: [...db.worktrees], kept };
    },
    cloneRepositoryCommand: async ({ url, parent }) => ({
      path: `${parent}/${url
        .split("/")
        .pop()!
        .replace(/\.git$/, "")}`,
    }),
    getStashCommand: async () => ({
      files: [
        {
          path: "src/a.ts",
          kind: "M",
          binary: false,
          diff: {
            added: 1,
            removed: 0,
            hunks: [
              {
                header: "@@ -1 +1,2 @@",
                lines: [{ kind: "added", oldLine: null, newLine: 2, text: "stashed line" }],
              },
            ],
          },
        },
      ],
    }),
    listGitOutputCommand: async () => ({
      records: [
        {
          time: "2026-01-01T10:00:00Z",
          dir: "/code/api",
          command: "git fetch -q origin",
          ok: true,
          durationMs: 120,
          output: "",
        },
      ],
    }),
    createPullRequestCommand: unsupported("createPullRequestCommand"),
    writeTerminalCommand: unsupported("writeTerminalCommand"),
    resizeTerminalCommand: unsupported("resizeTerminalCommand"),
    reopenTerminalCommand: unsupported("reopenTerminalCommand"),
    installPluginCommand: unsupported("installPluginCommand"),
    togglePluginCommand: unsupported("togglePluginCommand"),
    restartPluginCommand: unsupported("restartPluginCommand"),
    uninstallPluginCommand: unsupported("uninstallPluginCommand"),
    findSkillsCommand: unsupported("findSkillsCommand"),
    installSkillsCommand: unsupported("installSkillsCommand"),
    updateSkillCommand: unsupported("updateSkillCommand"),
  };
  db.commands = new Proxy(impl as unknown as FakeBackend["commands"], {
    get:
      (implemented, name: string) =>
      (...args: never[]) => {
        db.calls.push({ name, args });
        const command = implemented[name];
        return command
          ? command(...args)
          : Promise.reject(new Error(`fake backend: ${name} not implemented`));
      },
  });
  return db;
}

/** An agent session of the project `p1` that has not started, less what `fields` says. */
export function session(fields: Partial<Session> & Pick<Session, "id">): Session {
  return {
    projectId: "p1",
    title: "New agent",
    branch: `agent/${fields.id}`,
    baseBranch: null,
    worktreePath: null,
    status: "new",
    end: null,
    agentMode: "agent",
    model: null,
    effort: null,
    fast: false,
    compactAt: null,
    contextTokens: 0,
    archived: false,
    createdAt: "",
    updatedAt: "",
    ...fields,
  };
}

/** The session as it is stored, without what its last run says. */
export function toStored(listed: Session): StoredSession {
  const stored: Partial<Session> = structuredClone(listed);
  for (const field of ["status", "end", "contextTokens"] as const) delete stored[field];
  return stored as StoredSession;
}

/** The session apart from its last run, as they are listed. */
export const overview = (listed: Session): SessionOverview => ({
  session: toStored(listed),
  lastRun: listed.status === "new" ? null : lastRun(listed),
});

/** How the last run of a session is. */
export const lastRun = ({ id, status, end, contextTokens, updatedAt }: Session): AgentRun => ({
  id: `run-${id}`,
  sessionId: id,
  promptId: "u1",
  status,
  end,
  contextTokens,
  updatedAt,
});

/** A terminal in the folder of the project `p1`, with its shell running. */
export const terminal = (fields: Partial<Terminal> & Pick<Terminal, "id">): Terminal => ({
  projectId: "p1",
  title: "Terminal",
  branch: null,
  cwd: "/code/api",
  isOpen: true,
  ...fields,
});

export function project(id: string, name: string): Project {
  return { id, name, rootPath: `/code/${name}`, createdAt: "" };
}

/** A small model running on this machine, with nothing to tune. */
export function localModel(modelId: string, fields: Partial<Model> = {}): Model {
  return {
    ...opus,
    key: `ollama/${modelId}`,
    provider: "ollama",
    modelId,
    label: modelId,
    local: true,
    contextWindow: 32_000,
    efforts: [],
    fast: false,
    compaction: [],
    ...fields,
  };
}

/** A message of the session `s1`, from the user unless `fields` says otherwise. */
export function message(fields: Partial<Message> & Pick<Message, "id">): Message {
  return { sessionId: "s1", role: "user", blocks: [], model: null, createdAt: "", ...fields };
}

/** A text, or a block of any other type. */
type Part = string | Block;
const toBlock = (part: Part): Block => (typeof part === "string" ? { type: "text", text: part } : part);

/** What the user said in the session `s1`. */
export const prompt = (id: string, ...parts: Part[]) => message({ id, blocks: parts.map(toBlock) });

/** What the agent answered in the session `s1`, with the tools it used. */
export const reply = (id: string, ...parts: Part[]) =>
  message({ id, role: "assistant", blocks: parts.map(toBlock) });

export const toolUse = (id: string, name: string, input: Json = {}): Block => ({
  type: "tool_use",
  id,
  name,
  input,
});

/** The record of a call made in the session `s1`, done unless `fields` says otherwise. */
export function toolCall(fields: Partial<ToolCall> & Pick<ToolCall, "id" | "name" | "kind">): ToolCall {
  return {
    sessionId: "s1",
    toolUseId: fields.id,
    input: {},
    output: null,
    status: "done",
    meta: {},
    startedAt: "",
    finishedAt: null,
    ...fields,
  };
}

/** A conversation with nothing waiting for the user. */
export const history = (messages: Message[], toolCalls: ToolCall[] = []): SessionHistory => ({
  messages,
  toolCalls,
  pending: [],
});

/** The project folder on `main`, with nothing changed. */
export const repoStatus = (fields: Partial<RepoStatus> = {}): RepoStatus => ({
  branch: "main",
  upstream: null,
  ahead: 0,
  behind: 0,
  operation: null,
  changes: [],
  ...fields,
});

/** An edited file, not staged unless `fields` says so. */
export const fileChange = (path: string, fields: Partial<FileChange> = {}): FileChange => ({
  path,
  kind: "M",
  staged: false,
  added: 1,
  removed: 0,
  ...fields,
});

/** An MCP server run with `npx`, installed and on, that no agent has started. */
export const plugin = (fields: Partial<Plugin> & Pick<Plugin, "id" | "name">): Plugin => ({
  description: "",
  spec: { kind: "mcp", transport: { type: "stdio", command: "npx", args: [], env: [], secrets: [] } },
  enabled: true,
  source: null,
  toolPattern: null,
  server: null,
  ...fields,
});

/** An MCP server to install that needs nothing to be set. */
export const catalogEntry = (
  fields: Partial<CatalogEntry> & Pick<CatalogEntry, "id" | "name">,
): CatalogEntry => ({
  description: "",
  spec: { kind: "mcp", transport: { type: "stdio", command: "npx", args: [], env: [], secrets: [] } },
  category: null,
  homepage: null,
  inputs: [],
  ...fields,
});
