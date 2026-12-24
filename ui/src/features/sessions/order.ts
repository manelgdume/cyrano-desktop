import type { Session } from "@/ipc/api";

/** Sorts the last one used first. */
export const byLastUpdate = (one: Session, other: Session) => other.updatedAt.localeCompare(one.updatedAt);
