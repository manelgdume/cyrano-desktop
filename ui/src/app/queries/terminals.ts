import { useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { commands, type Terminal } from "@/ipc/api";
import { upsertById } from "@/lib/collections";
import { keys } from "./keys";

export const useTerminals = () =>
  useQuery({
    queryKey: keys.terminals,
    queryFn: () => commands.listTerminalsCommand().then((response) => response.terminals),
  });

/** Puts a terminal (new or reopened) into the cached list. */
export function upsertTerminal(queryClient: QueryClient, terminal: Terminal) {
  queryClient.setQueryData<Terminal[]>(keys.terminals, (list) => list && upsertById(list, terminal));
}

/** Its shell ended: the terminal stays, to be reopened. */
export function markTerminalEnded(queryClient: QueryClient, terminalId: string) {
  queryClient.setQueryData<Terminal[]>(keys.terminals, (list) =>
    list?.map((terminal) => (terminal.id === terminalId ? { ...terminal, isOpen: false } : terminal)),
  );
}

/** Ends a terminal's shell and removes it. */
export function useCloseTerminal() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (terminalId: string) => commands.closeTerminalCommand({ terminalId }),
    onSettled: () => queryClient.invalidateQueries({ queryKey: keys.terminals }),
  });
}
