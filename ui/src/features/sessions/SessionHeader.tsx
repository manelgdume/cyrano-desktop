import { ChevronRight, Layers, PanelRight } from "lucide-react";
import { useSessions } from "@/app/queries/sessions";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";
import { Swap } from "@/lib/motion";
import type { Project, Session } from "@/ipc/api";
import { useUi } from "@/stores/ui";
import { isActive } from "./status";
import { t } from "@/app/i18n";

function describeActive(count: number): string {
  if (count === 0) return t("No active");
  return count === 1 ? t("1 active") : t("{count} active", { count });
}

/** Where you are, how many agents are working (opens the sessions list) and the side panel. */
export function SessionHeader({ project, session }: { project?: Project; session?: Session }) {
  const sessions = useSessions();
  const rightOpen = useUi((ui) => ui.rightOpen);
  const toggleRight = useUi((ui) => ui.toggleRight);
  const openModal = useUi((ui) => ui.openModal);
  const activeCount = (sessions.data ?? []).filter(isActive).length;

  return (
    <header className="flex h-12 shrink-0 items-center gap-2.5 border-b border-border px-4">
      {project && <span className="text-muted-foreground">{project.name}</span>}
      {project && <ChevronRight size={ICON.sm} className="text-foreground-faint" />}
      <h1 className="m-0 min-w-0 flex-1 truncate text-sm font-medium">
        <Swap id={session?.title ?? "New session"} className="truncate">
          {session?.title ?? t("New session")}
        </Swap>
      </h1>
      <Button
        variant="ghost"
        onClick={() => openModal("sessions")}
        aria-haspopup="dialog"
        title={t("Manage sessions")}
        className="h-7.5 gap-1.75 px-2 text-foreground-subtle"
      >
        <Layers size={ICON.sm} />
        {describeActive(activeCount)}
      </Button>
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Toggle changes panel")}
        aria-pressed={rightOpen}
        onClick={toggleRight}
      >
        <PanelRight size={ICON.md} />
      </Button>
    </header>
  );
}
