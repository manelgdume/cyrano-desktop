import type { CatalogEntry, CatalogInput, HookEvent, McpTransport, PluginSpec, SkillUse } from "@/ipc/api";
import { HOOK_EVENTS } from "./hookEvents";
import { filterOf } from "./hookTools";

export type PluginKind = PluginSpec["kind"];

/** A variable of the environment of a server, or a header for one on the web. */
export interface ServerSetting {
  /** To tell the rows of the form apart. */
  id: number;
  name: string;
  value: string;
  /** Its value goes to the keychain. */
  secret: boolean;
}

/** What is written in the form that adds a plugin. */
export interface PluginDraft {
  name: string;
  description: string;
  /** The command or the address of a server, the instructions of a skill, the command of a hook. */
  content: string;
  /** Of a server. */
  settings: ServerSetting[];
  /** Whether a skill is in every prompt or only read when it is needed. */
  applies: SkillUse;
  /** When a hook runs, the tools it is for (none for all) and what their command or file must have. */
  event: HookEvent;
  tools: string[];
  pattern: string;
}

export const EMPTY_DRAFT: PluginDraft = {
  name: "",
  description: "",
  content: "",
  settings: [],
  applies: "when_relevant",
  event: "pre_tool_use",
  tools: [],
  pattern: "",
};

/** Splits a command line into words, keeping "quoted parts" together. */
export function splitArgs(line: string): string[] {
  return [...line.matchAll(/"([^"]*)"|'([^']*)'|(\S+)/g)].map(
    ([, doubleQuoted, singleQuoted, word]) => doubleQuoted ?? singleQuoted ?? word ?? "",
  );
}

export const isUrl = (content: string) => /^https?:\/\//i.test(content.trim());

/** What is installed: the plugin, and apart the secrets of its server, for the keychain. */
export interface Installation {
  spec: PluginSpec;
  secrets: { name: string; value: string }[];
}

export function fromDraft(kind: PluginKind, draft: PluginDraft): Installation {
  switch (kind) {
    case "mcp":
      return withSettings(transportOf(draft.content.trim()), draft.settings);
    case "skill":
      return { spec: { kind, content: draft.content, applies: draft.applies, files: [] }, secrets: [] };
    case "hook": {
      const { event, content: command } = draft;
      const tools = HOOK_EVENTS[event].aboutTool ? draft.tools : [];
      const canFilter = HOOK_EVENTS[event].aboutTool && filterOf(tools);
      const pattern = (canFilter && draft.pattern.trim()) || null;
      return { spec: { kind, event, tools, pattern, command }, secrets: [] };
    }
  }
}

/** A server on the web by its address, or one that runs here by its command. */
function transportOf(content: string): McpTransport {
  if (isUrl(content)) return { type: "http", url: content, headers: [], secrets: [] };
  const [command = "", ...args] = splitArgs(content);
  return { type: "stdio", command, args, env: [], secrets: [] };
}

/** Plain settings go in the environment or the headers of the server; secret ones are named in
 *  `secrets` and sent apart. Those without a value are left out. */
function withSettings(base: McpTransport, settings: Omit<ServerSetting, "id">[]): Installation {
  const filled = settings
    .map(({ name, value, secret }) => ({ name: name.trim(), value: value.trim(), secret }))
    .filter(({ name, value }) => name && value);
  const plain = filled
    .filter(({ secret }) => !secret)
    .map(({ name, value }): [string, string] => [name, value]);
  const secrets = filled.filter(({ secret }) => secret).map(({ name, value }) => ({ name, value }));
  const names = secrets.map(({ name }) => name);
  const transport: McpTransport =
    base.type === "stdio"
      ? { ...base, env: [...base.env, ...plain], secrets: names }
      : { ...base, headers: [...base.headers, ...plain], secrets: names };
  return { spec: { kind: "mcp", transport }, secrets };
}

/** An entry of the catalog with the user's values. */
export function fromCatalog(entry: CatalogEntry, values: Record<string, string>): Installation {
  if (entry.spec.kind !== "mcp") return { spec: entry.spec, secrets: [] };
  const settings = entry.inputs.map((input) => ({
    name: input.name,
    secret: input.secret,
    value: valueOf(input, values[input.name]),
  }));
  return withSettings(entry.spec.transport, settings);
}

/** What was typed or else its default, with what the server expects before it. */
function valueOf({ default: preset, prefix }: CatalogInput, typed?: string): string {
  const value = (typed ?? preset ?? "").trim();
  if (!value || !prefix || value.toLowerCase().startsWith(prefix.toLowerCase())) return value;
  return prefix + value;
}
