import type { FileChange } from "@/ipc/api";
import { shortPath } from "@/features/agent/format";

/** Files named in a message before "and N more". */
const MAX_NAMES = 3;

/** What a commit without a message says: the files it takes, which are the staged ones, or every
 *  one with `all` or when none is staged. */
export function defaultMessage(changes: FileChange[], { all = false } = {}): string {
  const staged = changes.filter((change) => change.staged);
  const taken = all || staged.length === 0 ? changes : staged;
  const names = [...new Set(taken.map((change) => shortPath(change.path).name))];
  const rest = names.length - MAX_NAMES;
  return `Update ${names.slice(0, MAX_NAMES).join(", ")}${rest > 0 ? ` and ${rest} more` : ""}`;
}
