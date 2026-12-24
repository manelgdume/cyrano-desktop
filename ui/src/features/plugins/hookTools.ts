import {
  Bot,
  FilePen,
  FilePlus,
  FileText,
  Folder,
  Plug,
  Search,
  Sparkles,
  Terminal,
  type LucideIcon,
} from "lucide-react";
import { msg, t } from "@/app/i18n";
import type { Plugin, PluginSpec } from "@/ipc/api";
import { HOOK_EVENTS } from "./hookEvents";

/** One or more tools that a hook is for together. */
export interface HookTool {
  label: string;
  hint?: string;
  icon: LucideIcon;
  /** What a hook has for it: names of tools, or a pattern of them. */
  names: string[];
}

interface HookToolGroup {
  label: string;
  tools: HookTool[];
}

const ANY_SERVER = "mcp__*";
const FILE_TOOLS = ["read_file", "edit_file", "write_file", "list_dir", "glob", "grep"];
const COMMAND_TOOLS = ["bash"];

/** The app's own tools. Render the texts through `t()`. */
const BUILTIN: HookToolGroup[] = [
  {
    label: msg("Files"),
    tools: [
      {
        label: msg("Edit files"),
        hint: msg("Changes a part of a file"),
        icon: FilePen,
        names: ["edit_file"],
      },
      {
        label: msg("Write files"),
        hint: msg("Creates or replaces a file"),
        icon: FilePlus,
        names: ["write_file"],
      },
      { label: msg("Read files"), icon: FileText, names: ["read_file"] },
      { label: msg("List folders"), icon: Folder, names: ["list_dir"] },
      {
        label: msg("Search"),
        hint: msg("By name or inside the files"),
        icon: Search,
        names: ["glob", "grep"],
      },
    ],
  },
  {
    label: msg("Terminal"),
    tools: [
      { label: msg("Run commands"), hint: msg("Git, tests, builds…"), icon: Terminal, names: COMMAND_TOOLS },
    ],
  },
  {
    label: msg("Agent"),
    tools: [
      {
        label: msg("Subagents"),
        hint: msg("Gives a task to another agent"),
        icon: Bot,
        names: ["spawn_agent"],
      },
      { label: msg("Read skills"), icon: Sparkles, names: ["use_skill"] },
    ],
  },
];

/** What a hook can be for, with the texts ready to show: the app's tools and the MCP servers of
 *  those plugins, one by one or all of them. */
export function hookToolGroups(plugins: Plugin[]): HookToolGroup[] {
  const translated = BUILTIN.map((group) => ({
    label: t(group.label),
    tools: group.tools.map((tool) => ({ ...tool, label: t(tool.label), hint: tool.hint && t(tool.hint) })),
  }));
  const servers = plugins.flatMap(({ name, toolPattern }) =>
    toolPattern ? [{ label: name, icon: Plug, names: [toolPattern] }] : [],
  );
  const anyServer = {
    label: t("Any MCP server"),
    hint: t("Also those you install later"),
    icon: Plug,
    names: [ANY_SERVER],
  };
  return [...translated, { label: t("MCP servers"), tools: [anyServer, ...servers] }];
}

const has = (tools: string[], tool: HookTool) => tool.names.every((name) => tools.includes(name));

/** Whether a hook for `tools` is for that one: its server also counts when it is for any. */
export const isFor = (tools: string[], tool: HookTool) =>
  has(tools, tool) || (tool.names[0]!.startsWith("mcp__") && tools.includes(ANY_SERVER));

/** The same tools, with that one or without it. Any server takes the place of each of them. */
export function withTool(tools: string[], tool: HookTool, chosen: boolean): string[] {
  const others = tools.filter((name) => !tool.names.includes(name));
  if (!chosen) return others;
  const isAnyServer = tool.names.includes(ANY_SERVER);
  return [...others.filter((name) => !isAnyServer || !name.startsWith("mcp__")), ...tool.names];
}

/** The tools of a hook as people call them; `null` when it is for any. */
export function toolLabels(tools: string[], plugins: Plugin[]): string | null {
  if (tools.length === 0) return null;
  const known = hookToolGroups(plugins)
    .flatMap((group) => group.tools)
    .filter((tool) => has(tools, tool));
  const others = tools.filter((name) => !known.some((tool) => tool.names.includes(name)));
  return [...known.map((tool) => tool.label), ...others].join(", ");
}

/** What the calls of those tools can be told apart by, if anything. */
export function filterOf(tools: string[]): "command" | "file" | "either" | null {
  const files = tools.length === 0 || tools.some((name) => FILE_TOOLS.includes(name));
  const commands = tools.length === 0 || tools.some((name) => COMMAND_TOOLS.includes(name));
  if (files && commands) return "either";
  if (files) return "file";
  return commands ? "command" : null;
}

/** When a hook runs and what for: `Before a tool runs · Run commands · git push`. */
export function describeHook(
  { event, tools, pattern }: Extract<PluginSpec, { kind: "hook" }>,
  plugins: Plugin[],
): string {
  return [t(HOOK_EVENTS[event].label), toolLabels(tools, plugins), pattern].filter(Boolean).join(" · ");
}
