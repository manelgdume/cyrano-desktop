import { useQueryClient } from "@tanstack/react-query";
import { Square } from "lucide-react";
import { useState } from "react";
import { keys } from "@/app/queries/keys";
import { useProjectName } from "@/app/queries/projects";
import { useSessions } from "@/app/queries/sessions";
import { useSettings } from "@/app/queries/settings";
import { Button, buttonVariants } from "@/components/ui/button";
import { Dialog, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { commands, errorMessage, type Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";
import { relativeTime } from "@/features/agent/format";
import { byLastUpdate } from "@/features/sessions/order";
import { isActive, STATUS } from "@/features/sessions/status";
import { StatusIcon } from "@/features/sessions/StatusIcon";
import { AnimatePresence, motion, pop, Row } from "@/lib/motion";
import { t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";

const ORDER = ["running", "needs_permission", "queued", "waiting_user", "done", "new", "stopped"] as const;

/** Every agent at a glance, with Stop and Stop all. */
export function SessionsModal() {
  const close = useUi((ui) => ui.openModal);
  const openSession = useUi((ui) => ui.openSession);
  const sessions = useSessions();
  const projectName = useProjectName();
  const settings = useSettings();
  const queryClient = useQueryClient();
  const [error, setError] = useState<string | null>(null);
  const agents = [...(sessions.data ?? [])].sort(
    (one, other) => ORDER.indexOf(one.status) - ORDER.indexOf(other.status) || byLastUpdate(one, other),
  );
  const active = agents.filter(isActive);

  // Not a mutation: several stops can be under way at once, and one that is not the last can fail.
  const stop = async (action: () => Promise<unknown>) => {
    setError(null);
    try {
      await action();
      await queryClient.invalidateQueries({ queryKey: keys.sessions });
    } catch (failure) {
      setError(errorMessage(failure));
    }
  };

  return (
    <Dialog label={t("Sessions")} onClose={() => close(null)}>
      <DialogHeader>
        <DialogTitle className="flex-1">{t("Sessions")}</DialogTitle>
        <span className="text-xs text-muted-foreground">
          {t("{count} active · up to {max} in parallel", {
            count: active.length,
            max: settings.data?.maxParallelAgents ?? "…",
          })}
        </span>
        <Button
          variant="outline"
          size="xs"
          disabled={active.length === 0}
          onClick={() => void stop(() => commands.stopAllSessionsCommand())}
          className="text-danger hover:text-danger"
        >
          <Square size={ICON.xs} />
          {t("Stop all")}
        </Button>
      </DialogHeader>
      <ErrorMessage error={error} className="px-4 pt-2 text-xs" />
      <div className="min-h-0 overflow-y-auto p-1.5">
        <AnimatePresence initial={false}>
          {agents.length === 0 && (
            <Row key="none">
              <p className="m-3 text-muted-foreground">{t("No agent sessions yet.")}</p>
            </Row>
          )}
          {agents.map((session) => (
            <Row key={session.id}>
              <AgentLine
                session={session}
                projectName={projectName(session.projectId)}
                onOpen={() => {
                  close(null);
                  openSession(session.id);
                }}
                onStop={() => void stop(() => commands.stopSessionCommand({ sessionId: session.id }))}
              />
            </Row>
          ))}
        </AnimatePresence>
      </div>
    </Dialog>
  );
}

interface AgentLineProps {
  session: Session;
  projectName: string;
  onOpen: () => void;
  onStop: () => void;
}

/** An agent, which opens on click, with Stop while it is working. */
function AgentLine({ session, projectName, onOpen, onStop }: AgentLineProps) {
  return (
    <div className="flex h-10 items-center gap-2.5 rounded-md px-2.5 hover:bg-hover">
      <StatusIcon status={session.status} />
      <button type="button" onClick={onOpen} className="flex min-w-0 flex-1 flex-col text-left">
        <span className="truncate text-foreground">{session.title}</span>
        <span className="truncate text-xs text-muted-foreground">
          <span style={{ color: STATUS[session.status].color }}>{t(STATUS[session.status].label)}</span> ·{" "}
          {projectName} · {relativeTime(session.updatedAt)}
        </span>
      </button>
      <AnimatePresence initial={false}>
        {isActive(session) && (
          <motion.button
            key="stop"
            {...pop}
            type="button"
            aria-label={t("Stop {title}", { title: session.title })}
            onClick={onStop}
            className={buttonVariants({ variant: "outline", size: "xs", className: "px-2" })}
          >
            <Square size={ICON.xs} />
            {t("Stop")}
          </motion.button>
        )}
      </AnimatePresence>
    </div>
  );
}
