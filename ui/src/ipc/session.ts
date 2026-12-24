import type { AgentRun, Session, SessionOverview, StoredSession } from "./api";

/** What the last run of a session says of it. */
type RunState = Pick<Session, "status" | "end" | "contextTokens">;

const NEVER_RAN: RunState = { status: "new", end: null, contextTokens: 0 };

/** Dates come as ISO texts, which sort like the dates they are. */
const latest = (one: string, other: string) => (one > other ? one : other);

/** A session with how its last run is. */
export function toSession({ session, lastRun }: SessionOverview): Session {
  return lastRun ? withRun({ ...session, ...NEVER_RAN }, lastRun) : { ...session, ...NEVER_RAN };
}

/** The session once `run`, its last one, has changed. */
export function withRun(session: Session, run: AgentRun): Session {
  return {
    ...session,
    status: run.status,
    end: run.end,
    contextTokens: run.contextTokens,
    updatedAt: latest(session.updatedAt, run.updatedAt),
  };
}

/** `stored` in the place of `listed`, whose runs are still the same. */
export function withStored(stored: StoredSession, listed: Session | undefined): Session {
  if (!listed) return { ...stored, ...NEVER_RAN };
  return { ...listed, ...stored, updatedAt: latest(listed.updatedAt, stored.updatedAt) };
}
