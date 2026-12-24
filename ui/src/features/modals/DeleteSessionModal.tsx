import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Trash2 } from "lucide-react";
import { useCallback } from "react";
import { t, tx } from "@/app/i18n";
import { refreshSessions, useSession } from "@/app/queries/sessions";
import { ConfirmDialog } from "@/components/confirm-dialog";
import { isActive } from "@/features/sessions/status";
import { commands, type Session } from "@/ipc/api";
import { useUi } from "@/stores/ui";

/** Deletes a session after asking: its conversation, worktree and terminals go with it. */
export function DeleteSessionModal({ sessionId }: { sessionId: string }) {
  const askDelete = useUi((ui) => ui.askDelete);
  const forgetSession = useUi((ui) => ui.forgetSession);
  const session = useSession(sessionId);
  const queryClient = useQueryClient();
  const close = useCallback(() => askDelete(null), [askDelete]);
  const remove = useMutation({
    mutationFn: (session: Session) => commands.deleteSessionCommand({ sessionId: session.id }),
    onSuccess: (_deleted, { id, projectId }) => {
      forgetSession(id);
      close();
      return refreshSessions(queryClient, projectId);
    },
  });

  return (
    <ConfirmDialog
      label={t("Delete session")}
      title={t("Delete this session?")}
      icon={Trash2}
      action={remove.isPending ? t("Deleting…") : t("Delete session")}
      pending={remove.isPending}
      disabled={!session}
      error={remove.error}
      onCancel={close}
      onConfirm={() => session && remove.mutate(session)}
    >
      <p className="m-0 text-sm text-foreground-dim">
        {tx("{title} and its conversation will be deleted. This can't be undone.", {
          title: <span className="text-foreground">“{session?.title ?? t("This session")}”</span>,
        })}
      </p>
      {session?.worktreePath && (
        <p className="m-0 text-sm text-foreground-dim">
          {tx("Its worktree is removed too, {uncommitted}, along with any terminal open in it.", {
            uncommitted: <span className="text-foreground">{t("uncommitted changes included")}</span>,
          })}
          {session.branch && (
            <>
              {" "}
              {tx("The branch {branch} and its commits are kept.", {
                branch: <code className="font-mono text-xs text-foreground">{session.branch}</code>,
              })}
            </>
          )}
        </p>
      )}
      {session && isActive(session) && (
        <p className="m-0 text-sm text-status-permission">{t("The agent will be stopped first.")}</p>
      )}
    </ConfirmDialog>
  );
}
