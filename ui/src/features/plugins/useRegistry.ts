import { useInfiniteQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { keys } from "@/app/queries/keys";
import { commands } from "@/ipc/api";

const SEARCH_DELAY_MS = 350;
/** The registry refuses a shorter search. */
export const MIN_SEARCH = 3;

/** The servers of the MCP registry whose name has the text, a page at a time. `search` is what they
 *  are for; `null` when there is nothing to look for. */
export function useRegistry(text: string) {
  const search = useSettledSearch(text);
  const registry = useInfiniteQuery({
    queryKey: keys.registry(search),
    queryFn: ({ pageParam }) => commands.searchRegistryCommand({ search: search ?? "", cursor: pageParam }),
    enabled: search !== null,
    initialPageParam: null as string | null,
    getNextPageParam: (last) => last.nextCursor ?? undefined,
    staleTime: 10 * 60_000,
  });
  return { search, registry };
}

/** The text once typing pauses, when it is long enough to look for. */
function useSettledSearch(text: string): string | null {
  const [search, setSearch] = useState<string | null>(null);
  useEffect(() => {
    const trimmed = text.trim();
    const timer = setTimeout(() => setSearch(trimmed.length >= MIN_SEARCH ? trimmed : null), SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  }, [text]);
  return search;
}
