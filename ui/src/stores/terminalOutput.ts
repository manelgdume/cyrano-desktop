// PTY output arrives as events whether or not a terminal view is mounted. A bounded backlog is
// kept per terminal, so a view that mounts later (tab switch) can replay it.

type Listener = (data: string) => void;

const MAX_BACKLOG = 256 * 1024;
const backlog = new Map<string, string>();
const listeners = new Map<string, Set<Listener>>();

export function pushOutput(terminalId: string, data: string) {
  const before = backlog.get(terminalId) ?? "";
  const next = before + data;
  backlog.set(terminalId, next.length > MAX_BACKLOG ? next.slice(next.length - MAX_BACKLOG) : next);
  listeners.get(terminalId)?.forEach((listener) => listener(data));
}

/** Calls `listener` with the backlog first, then with every new chunk. */
export function subscribeOutput(terminalId: string, listener: Listener): () => void {
  const replay = backlog.get(terminalId);
  if (replay) listener(replay);
  let set = listeners.get(terminalId);
  if (!set) listeners.set(terminalId, (set = new Set()));
  set.add(listener);
  return () => set.delete(listener);
}

export function clearOutput(terminalId: string) {
  backlog.delete(terminalId);
}
