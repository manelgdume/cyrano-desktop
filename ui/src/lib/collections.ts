/** `list` with `item` in the place of the one with its id, or at the end. */
export function upsertById<T extends { id: string }>(list: T[], item: T): T[] {
  const index = list.findIndex((other) => other.id === item.id);
  if (index < 0) return [...list, item];
  const next = [...list];
  next[index] = item;
  return next;
}

/** The items by what `keyOf` says of each, keys and items in the order they come. */
export function groupBy<K, T>(list: T[], keyOf: (item: T) => K): Map<K, T[]> {
  const groups = new Map<K, T[]>();
  for (const item of list) {
    const key = keyOf(item);
    groups.set(key, [...(groups.get(key) ?? []), item]);
  }
  return groups;
}

/** `set` without `item` when it has it, or with it when it doesn't. */
export function toggled<T>(set: ReadonlySet<T>, item: T): Set<T> {
  const next = new Set(set);
  if (!next.delete(item)) next.add(item);
  return next;
}
