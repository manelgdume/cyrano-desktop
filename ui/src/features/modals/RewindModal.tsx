import { RotateCcw } from "lucide-react";
import { useCallback } from "react";
import { t, tx } from "@/app/i18n";
import { useRewindFiles, useRewindSession } from "@/app/queries/rewindAndFork";
import { useHistory, useSession } from "@/app/queries/sessions";
import { ConfirmDialog } from "@/components/confirm-dialog";
import { isActive } from "@/features/sessions/status";
import type { RewindFiles } from "@/ipc/api";
import { useUi } from "@/stores/ui";

/** What happens to the files, and which of the user's own edits are lost. */
function FilesSummary({ files }: { files: RewindFiles }) {
  const { restored, editedByOthers } = files;
  if (restored.length === 0) {
    return (
      <p className="m-0 text-sm text-foreground-dim">
        {t("No files change. Outside a git repository only the conversation goes back.")}
      </p>
    );
  }
  return (
    <>
      <p className="m-0 text-sm text-foreground-dim">
        {tx("{files} to how they were when you sent it. Your other changes stay. This can't be undone.", {
          files: (
            <span className="text-foreground" title={restored.join("\n")}>
              {restored.length === 1
                ? t("The file the agent changed goes back")
                : t("The {count} files the agent changed go back", { count: restored.length })}
            </span>
          ),
        })}
      </p>
      {editedByOthers.length > 0 && (
        <div className="flex flex-col gap-1 text-sm">
          <p className="m-0 text-status-permission">
            {t("These were also edited while the agent was not working. Those edits are lost:")}
          </p>
          <ul className="m-0 max-h-40 list-none overflow-y-auto p-0 font-mono text-xs">
            {editedByOthers.map((path) => (
              <li key={path} className="break-all">
                {path}
              </li>
            ))}
          </ul>
        </div>
      )}
    </>
  );
}

/** Asks before going back to a prompt: the conversation from it on and what the agent did to
 *  the files since are discarded. */
export function RewindModal({ sessionId, messageId }: { sessionId: string; messageId: string }) {
  const askRewind = useUi((ui) => ui.askRewind);
  const session = useSession(sessionId);
  const history = useHistory(sessionId);
  const files = useRewindFiles(sessionId, messageId);
  const rewind = useRewindSession();
  const close = useCallback(() => askRewind(null), [askRewind]);

  const messages = history.data?.messages ?? [];
  const index = messages.findIndex((message) => message.id === messageId);
  const dropped = index < 0 ? 0 : messages.length - index;

  return (
    <ConfirmDialog
      label={t("Rewind session")}
      title={t("Rewind to this message?")}
      icon={RotateCcw}
      action={rewind.isPending ? t("Rewinding…") : t("Rewind and discard changes")}
      pending={rewind.isPending}
      // Not before the user can read what is lost.
      disabled={!files.data || files.isFetching}
      error={rewind.error ?? files.error}
      onCancel={close}
      onConfirm={() => rewind.mutate({ sessionId, messageId }, { onSuccess: close })}
    >
      <p className="m-0 text-sm text-foreground-dim">
        {dropped > 1
          ? t(
              "The message and everything after it leave the conversation ({dropped} messages). It goes back to the input so you can edit it and send it again.",
              { dropped },
            )
          : t(
              "The message and everything after it leave the conversation. It goes back to the input so you can edit it and send it again.",
            )}
      </p>
      {files.data && <FilesSummary files={files.data} />}
      {session && isActive(session) && (
        <p className="m-0 text-sm text-status-permission">{t("The agent will be stopped first.")}</p>
      )}
    </ConfirmDialog>
  );
}
