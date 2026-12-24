import { msg } from "@/app/i18n";
import type { HookEvent } from "@/ipc/api";

interface HookEventInfo {
  /** Render through `t()`, as the rest. */
  label: string;
  /** What a hook for it could do, to start from. */
  example: string;
  hint?: string;
  /** Whether it is about one tool call, so a hook can be only for some. */
  aboutTool: boolean;
  /** What a hook finds in its environment, besides `COMMON_ENV`. */
  env: string[];
}

const COMMON_ENV = ["CYRANO_EVENT", "CYRANO_SESSION_ID", "CYRANO_PROJECT_ID"];
const TOOL_ENV = ["CYRANO_TOOL", "CYRANO_TOOL_TARGET", "CYRANO_TOOL_INPUT"];

/** When a hook can run, in the order it happens. */
export const HOOK_EVENTS: Record<HookEvent, HookEventInfo> = {
  run_started: {
    label: msg("When an agent starts"),
    example: "pnpm install",
    aboutTool: false,
    env: [],
  },
  pre_tool_use: {
    label: msg("Before a tool runs"),
    example: "node scripts/check-command.js",
    hint: msg("If it exits with a non-zero code the tool does not run, and the agent reads why."),
    aboutTool: true,
    env: TOOL_ENV,
  },
  post_tool_use: {
    label: msg("After a tool runs"),
    example: "node scripts/format-file.js",
    aboutTool: true,
    env: [...TOOL_ENV, "CYRANO_TOOL_OUTPUT"],
  },
  tool_failed: {
    label: msg("When a tool fails"),
    example: "node scripts/log-error.js",
    aboutTool: true,
    env: [...TOOL_ENV, "CYRANO_TOOL_OUTPUT"],
  },
  permission_requested: {
    label: msg("When it needs your approval"),
    example: "node scripts/notify.js",
    aboutTool: true,
    env: TOOL_ENV,
  },
  run_ended: {
    label: msg("When an agent finishes"),
    example: "pnpm lint --fix",
    aboutTool: false,
    env: ["CYRANO_RUN_END"],
  },
};

export const hookEnv = (event: HookEvent) => [...COMMON_ENV, ...HOOK_EVENTS[event].env];
