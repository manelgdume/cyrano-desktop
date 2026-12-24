import { ChevronRight, Inbox } from "lucide-react";
import { useInbox } from "@/app/queries/sessions";
import { useProjectName } from "@/app/queries/projects";
import { Page } from "@/components/page";
import { ItemGroup } from "@/components/ui/item";
import { ICON } from "@/lib/icons";
import { AnimatePresence, Row } from "@/lib/motion";
import type { Session } from "@/ipc/api";
import { useUi } from "@/stores/ui";
import { relativeTime } from "@/features/agent/format";
import { StatusIcon } from "@/features/sessions/StatusIcon";
import { t, msg } from "@/app/i18n";

const GROUPS: { status: Session["status"]; title: string }[] = [
  { status: "needs_permission", title: msg("Needs permission") },
  { status: "waiting_user", title: msg("Waiting for you") },
  { status: "done", title: msg("Ready for review") },
];

/** Sessions waiting on you, in the main area: permission requests first, then questions,
 *  then finished work to review. Opening one goes to its chat. */
export function InboxPage() {
  const inbox = useInbox();
  const projectName = useProjectName();
  const openSession = useUi((ui) => ui.openSession);
  const list = inbox.data ?? [];

  return (
    <Page
      title={t("Inbox")}
      aside={
        list.length > 0 && (
          <span className="text-xs text-muted-foreground">
            {list.length === 1 ? t("1 session") : t("{count} sessions", { count: list.length })}
          </span>
        )
      }
    >
      <div className="mx-auto flex max-w-thread flex-col gap-7">
        {inbox.isSuccess && list.length === 0 && (
          <div className="flex flex-col items-center gap-2 pt-16 text-center text-muted-foreground">
            <Inbox size={ICON.lg} />
            <p className="m-0 text-sm font-medium text-foreground-subtle">
              {t("Nothing needs you right now")}
            </p>
            <p className="m-0 max-w-80 text-sm">
              {t("Agents that ask for permission, wait for an answer or finish their work show up here.")}
            </p>
          </div>
        )}
        {GROUPS.map((group) => {
          const rows = list.filter((session) => session.status === group.status);
          if (rows.length === 0) return null;
          return (
            <section key={group.status} aria-label={t(group.title)} className="flex flex-col gap-2">
              <h2 className="m-0 flex items-center gap-2 text-xs font-normal text-muted-foreground">
                {t(group.title)}
                <span className="text-foreground-faint">{rows.length}</span>
              </h2>
              <ItemGroup>
                <AnimatePresence initial={false}>
                  {rows.map((session) => (
                    <Row key={session.id} layout="position" role="listitem">
                      <button
                        type="button"
                        onClick={() => openSession(session.id)}
                        className="group flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-hover"
                      >
                        <span className="flex w-4 shrink-0 justify-center">
                          <StatusIcon status={session.status} />
                        </span>
                        <span className="flex min-w-0 flex-1 flex-col">
                          <span className="truncate text-sm text-foreground">{session.title}</span>
                          <span className="truncate text-xs text-muted-foreground">
                            {projectName(session.projectId)}
                            {session.branch ? ` · ${session.branch}` : ""}
                          </span>
                        </span>
                        <span className="shrink-0 text-right text-xs whitespace-nowrap text-foreground-faint">
                          {relativeTime(session.updatedAt)}
                        </span>
                        <ChevronRight
                          size={ICON.sm}
                          className="shrink-0 text-foreground-faint group-hover:text-foreground"
                        />
                      </button>
                    </Row>
                  ))}
                </AnimatePresence>
              </ItemGroup>
            </section>
          );
        })}
      </div>
    </Page>
  );
}
