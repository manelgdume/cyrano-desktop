import { GitFork, RotateCcw } from "lucide-react";
import { t } from "@/app/i18n";
import { useForkSession } from "@/app/queries/rewindAndFork";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { SentAttachments } from "@/features/attachments/SentAttachments";
import type { Attachment, Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";

/** A prompt of the user's. Hovering it offers going back to it, or forking from it. */
export function UserBubble({
  text,
  attachments,
  session,
  messageId,
}: {
  text: string;
  attachments: Attachment[];
  session: Session;
  messageId: string;
}) {
  const askRewind = useUi((ui) => ui.askRewind);
  const fork = useForkSession();
  return (
    <>
      <div className="group/bubble relative">
        <div className="flex flex-col gap-3 rounded-lg border border-border bg-hover px-4 py-3.5">
          {attachments.length > 0 && <SentAttachments sessionId={session.id} attachments={attachments} />}
          {text && <p className="m-0 whitespace-pre-wrap text-foreground">{text}</p>}
        </div>
        <div className="absolute -bottom-3 right-3 flex gap-0.5 rounded-md border border-border bg-card p-0.5 opacity-0 shadow-sm transition-opacity group-hover/bubble:opacity-100 focus-within:opacity-100">
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label={t("Rewind to here")}
            title={t("Rewind to here")}
            onClick={() => askRewind({ sessionId: session.id, messageId })}
          >
            <RotateCcw size={ICON.sm} />
          </Button>
          <Button
            size="icon-sm"
            variant="ghost"
            aria-label={t("Fork from here")}
            title={t("Fork from here")}
            disabled={fork.isPending}
            onClick={() => fork.mutate({ sessionId: session.id, messageId })}
          >
            <GitFork size={ICON.sm} />
          </Button>
        </div>
      </div>
      <ErrorMessage error={fork.error} className="pt-4" />
    </>
  );
}
