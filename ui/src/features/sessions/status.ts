import type { Session, SessionStatus } from "@/ipc/api";
import { msg } from "@/app/i18n";

export interface StatusMeta {
  /** Pill label in the session header and the sessions manager; render it through `t()`. */
  label: string;
  /** Short lowercase text under the title in the sidebar. */
  meta: string;
  /** CSS color (token) for dots and meta text. */
  color: string;
  attention: boolean;
}

/** Labels and colors from the mockup. */
export const STATUS: Record<SessionStatus, StatusMeta> = {
  new: {
    label: msg("Not started"),
    meta: msg("not started"),
    color: "var(--color-status-new)",
    attention: false,
  },
  queued: { label: msg("Queued"), meta: msg("queued"), color: "var(--color-status-new)", attention: false },
  running: {
    label: msg("Running"),
    meta: msg("working"),
    color: "var(--color-status-running)",
    attention: false,
  },
  waiting_user: {
    label: msg("Waiting for you"),
    meta: msg("waiting for you"),
    color: "var(--color-status-waiting)",
    attention: true,
  },
  needs_permission: {
    label: msg("Needs permission"),
    meta: msg("needs permission"),
    color: "var(--color-status-permission)",
    attention: true,
  },
  done: {
    label: msg("Ready for review"),
    meta: msg("ready for review"),
    color: "var(--color-status-done)",
    attention: false,
  },
  stopped: {
    label: msg("Stopped"),
    meta: msg("stopped"),
    color: "var(--color-status-stopped)",
    attention: false,
  },
};

const ACTIVE: ReadonlySet<SessionStatus> = new Set(["running", "queued", "needs_permission"]);

/** Working, or about to: it has to stop before it is archived, deleted or given another prompt. */
export const isActive = (session: Pick<Session, "status">) => ACTIVE.has(session.status);

/** It has no prompt: none was sent yet, or it was rewound to the first one. */
export const isEmptySession = (session: Pick<Session, "status">) => session.status === "new";

export function attentionCount(statuses: SessionStatus[]): number {
  return statuses.filter((status) => STATUS[status].attention).length;
}
