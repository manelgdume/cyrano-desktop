import type { AgentMode, Effort, SessionChanges } from "@/ipc/api";
import { changeTo } from "@/ipc/change";

/** Choices made on the landing, applied to the session it creates. What is `undefined` was not
 *  touched there. */
export interface LandingOptions {
  /** `null`: the settings default. */
  model?: string | null;
  /** `null`: the settings default. */
  effort?: Effort | null;
  fast?: boolean;
  /** `null`: no compaction. */
  compactAt?: number | null;
  mode: AgentMode;
}

export const UNTOUCHED: LandingOptions = { mode: "agent" };

/** What to change in the session just created, which has every default; `null` when nothing. */
export function changesFor({ model, effort, fast, compactAt, mode }: LandingOptions): SessionChanges | null {
  const isUntouched =
    !model && effort === undefined && fast === undefined && compactAt === undefined && mode === "agent";
  if (isUntouched) return null;
  return {
    agentMode: mode === "agent" ? undefined : mode,
    model: model ? changeTo(model) : undefined,
    effort: effort === undefined ? undefined : changeTo(effort),
    fast,
    compactAt: compactAt === undefined ? undefined : changeTo(compactAt),
  };
}
