import { useMutation, useQueryClient } from "@tanstack/react-query";
import { upsertTerminal } from "@/app/queries/terminals";
import { commands } from "@/ipc/api";
import { terminalTab, useUi } from "@/stores/ui";
import { useOnScreen } from "@/features/sessions/useOnScreen";

/** A terminal's size until it is laid out. */
export const INITIAL_SIZE = { cols: 100, rows: 30 };

export type NewTerminal = ReturnType<typeof useNewTerminal>;

/** Opens a terminal tab in the side panel, in the project on screen and inside the active
 *  agent's worktree if it has one. */
export function useNewTerminal() {
  const queryClient = useQueryClient();
  const onScreen = useOnScreen();
  const openPanelTab = useUi((ui) => ui.openPanelTab);
  const open = useMutation({
    mutationFn: (request: { projectId: string; inSession: string | null }) =>
      commands
        .openTerminalCommand({ projectId: request.projectId, inSession: request.inSession, ...INITIAL_SIZE })
        .then((response) => response.terminal),
    onSuccess: (terminal) => {
      upsertTerminal(queryClient, terminal);
      openPanelTab(terminalTab(terminal.id));
    },
  });
  return {
    pending: open.isPending,
    error: open.error,
    canCreate: onScreen.hasProjects,
    create(projectId?: string) {
      const { session: active, projectId: current } = onScreen.read();
      const targetId = projectId ?? current;
      if (!targetId) return;
      const inSession = active?.worktreePath ? active.id : null;
      open.mutate({ projectId: targetId, inSession });
    },
  };
}
