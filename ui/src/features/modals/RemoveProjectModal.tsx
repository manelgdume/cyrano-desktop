import { useMutation, useQueryClient } from "@tanstack/react-query";
import { FolderX } from "lucide-react";
import { useCallback } from "react";
import { t, tx } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { useProject } from "@/app/queries/projects";
import { useSessions } from "@/app/queries/sessions";
import { ConfirmDialog } from "@/components/confirm-dialog";
import { isActive } from "@/features/sessions/status";
import { commands, type Project, type Session } from "@/ipc/api";
import { useUi } from "@/stores/ui";

/** Removes a project from Cyrano after asking. Its folder on disk is never touched. */
export function RemoveProjectModal({ projectId }: { projectId: string }) {
  const askRemoveProject = useUi((ui) => ui.askRemoveProject);
  const project = useProject(projectId);
  const sessions = (useSessions().data ?? []).filter((session) => session.projectId === projectId);
  const working = sessions.filter(isActive);
  const close = useCallback(() => askRemoveProject(null), [askRemoveProject]);
  const remove = useRemoveProject(close);

  return (
    <ConfirmDialog
      label={t("Remove project")}
      title={t("Remove “{name}” from Cyrano?", { name: project?.name ?? t("project") })}
      icon={FolderX}
      action={remove.isPending ? t("Removing…") : t("Remove project")}
      pending={remove.isPending}
      disabled={!project}
      error={remove.error}
      onCancel={close}
      onConfirm={() => project && remove.mutate({ project, sessions })}
    >
      <p className="m-0 text-sm text-foreground-dim">
        <WhatIsDeleted agents={sessions.length} /> {t("Its permission rules go too. This can't be undone.")}
      </p>
      <p className="m-0 text-sm text-foreground-dim">
        {tx("The folder {path} stays on disk, with its branches and commits.", {
          path: <code className="font-mono text-xs break-all text-foreground">{project?.rootPath}</code>,
        })}
      </p>
      {working.length > 0 && (
        <p className="m-0 text-sm text-status-permission">
          {working.length === 1
            ? t("1 agent is working and will be stopped first.")
            : t("{count} agents are working and will be stopped first.", { count: working.length })}
        </p>
      )}
    </ConfirmDialog>
  );
}

/** Removes the project with its sessions, once its agents have stopped. `onRemoved` runs before
 *  the lists are asked for again. */
function useRemoveProject(onRemoved: () => void) {
  const queryClient = useQueryClient();
  const forgetSession = useUi((ui) => ui.forgetSession);
  return useMutation({
    mutationFn: ({ project }: { project: Project; sessions: Session[] }) =>
      commands.deleteProjectCommand({ projectId: project.id }),
    onSuccess: (_removed, { project, sessions }) => {
      for (const session of sessions) forgetSession(session.id);
      if (useUi.getState().homeProjectId === project.id) useUi.setState({ homeProjectId: null });
      onRemoved();
      return Promise.all([
        queryClient.invalidateQueries({ queryKey: keys.projects }),
        queryClient.invalidateQueries({ queryKey: keys.sessions }),
        queryClient.invalidateQueries({ queryKey: keys.inbox }),
        queryClient.invalidateQueries({ queryKey: keys.terminals }),
      ]);
    },
  });
}

/** The sentence that says what goes with a project that has that many `agents`. */
function WhatIsDeleted({ agents }: { agents: number }) {
  const uncommitted = <span className="text-foreground">{t("uncommitted changes included")}</span>;
  if (agents === 0) return t("It has no sessions.");
  if (agents === 1)
    return tx("Its {sessions} deleted with its conversation, worktree ({uncommitted}) and terminals.", {
      sessions: <span className="text-foreground">{t("session is")}</span>,
      uncommitted,
    });
  return tx("Its {sessions} deleted with their conversations, worktrees ({uncommitted}) and terminals.", {
    sessions: <span className="text-foreground">{t("{count} sessions are", { count: agents })}</span>,
    uncommitted,
  });
}
