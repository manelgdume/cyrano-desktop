import type { Change } from "./api";

/** The change that leaves `value` stored; `null` goes back to the default. */
export function changeTo<T>(value: T | null): Change<T> {
  return value === null ? { type: "reset" } : { type: "set", value };
}

/** What is stored once `change` is applied; without one, `stored` is kept. */
export function applyChange<T>(stored: T | null, change?: Change<T> | null): T | null {
  if (!change) return stored;
  return change.type === "set" ? change.value : null;
}
