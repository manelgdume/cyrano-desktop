import { MoreHorizontal } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { STATUS } from "@/features/sessions/status";
import { StatusIcon } from "@/features/sessions/StatusIcon";
import type { Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import { useUi } from "@/stores/ui";
import type { RowMenu } from "./useRowMenu";

/** An agent session under its project: its title and what it is doing. */
export function SessionRow({
  session,
  current,
  menu,
}: {
  session: Session;
  /** It is the one on screen. */
  current: boolean;
  menu: RowMenu;
}) {
  const openSession = useUi((ui) => ui.openSession);
  const status = STATUS[session.status];
  return (
    <>
      <button
        type="button"
        aria-current={current ? "page" : undefined}
        onClick={() => openSession(session.id)}
        className={cn(
          "flex items-start gap-2 rounded-md py-1.5 pr-8 pl-7.5 text-left",
          current ? "bg-active text-foreground" : "text-foreground-dim hover:bg-hover",
        )}
      >
        <span className="flex h-4.5 w-3.5 shrink-0 translate-y-0.5 items-center justify-center">
          <StatusIcon status={session.status} />
        </span>
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="truncate">{session.title}</span>
          <span className="text-xs" style={{ color: status.color }}>
            {t(status.meta)}
          </span>
        </span>
      </button>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("{title} options", { title: session.title })}
        aria-haspopup="menu"
        title={t("More options")}
        onClick={menu.openFor("session", session.id)}
        className={cn(
          "absolute top-1.5 right-1.5 rounded-sm group-hover:opacity-100 focus-visible:opacity-100",
          menu.open?.id === session.id ? "opacity-100" : "opacity-0",
        )}
      >
        <MoreHorizontal size={ICON.sm} />
      </Button>
    </>
  );
}
