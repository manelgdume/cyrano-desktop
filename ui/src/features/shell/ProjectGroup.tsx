import { ChevronRight, Folder, MoreHorizontal, Plus } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import type { Project, Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { AnimatePresence, Collapse, Row } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { useUi } from "@/stores/ui";
import { SessionRow } from "./SessionRow";
import type { RowMenu } from "./useRowMenu";

/** A project with its agent sessions folded under it. */
export function ProjectGroup({
  project,
  sessions,
  menu,
  onNewAgent,
}: {
  project: Project;
  sessions: Session[];
  menu: RowMenu;
  onNewAgent: () => void;
}) {
  const open = useUi((ui) => !ui.collapsed[project.id]);
  const onScreenId = useUi((ui) => (ui.page === "main" ? ui.activeId : null));
  return (
    <div className="flex flex-col gap-px">
      <ProjectRow project={project} open={open} menu={menu} onNewAgent={onNewAgent} />
      <Collapse open={open} className="flex flex-col gap-px">
        <AnimatePresence initial={false}>
          {sessions.map((session) => (
            <Row
              key={session.id}
              className="group relative flex flex-col"
              onContextMenu={menu.openFor("session", session.id)}
            >
              <SessionRow session={session} current={session.id === onScreenId} menu={menu} />
            </Row>
          ))}
          {sessions.length === 0 && (
            <Row key="empty" className="py-1.5 pr-2.5 pl-12.5 text-xs text-muted-foreground">
              {t("No active sessions")}
            </Row>
          )}
        </AnimatePresence>
      </Collapse>
    </div>
  );
}

function ProjectRow({
  project,
  open,
  menu,
  onNewAgent,
}: {
  project: Project;
  open: boolean;
  menu: RowMenu;
  onNewAgent: () => void;
}) {
  const toggleProject = useUi((ui) => ui.toggleProject);
  return (
    <div
      className="group relative rounded-md hover:bg-hover focus-within:bg-hover"
      onContextMenu={menu.openFor("project", project.id)}
    >
      <button
        type="button"
        aria-expanded={open}
        onClick={() => toggleProject(project.id)}
        title={project.rootPath}
        className="flex h-8 w-full items-center gap-2 rounded-md pr-14.5 pl-2.5 text-left text-foreground-dim"
      >
        {/* Nudged down a pixel: centered on the line box they sit high of the letters' middle. */}
        <ChevronRight
          size={ICON.xs}
          className={cn(
            "shrink-0 translate-y-px text-muted-foreground transition-transform",
            open && "rotate-90",
          )}
        />
        <Folder size={ICON.sm} className="shrink-0 translate-y-px text-muted-foreground" />
        <span className="min-w-0 flex-1 truncate font-medium">{project.name}</span>
      </button>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("{name} options", { name: project.name })}
        aria-haspopup="menu"
        title={t("More options")}
        onClick={menu.openFor("project", project.id)}
        className={cn(
          "absolute top-1 right-7 rounded-sm text-foreground-dim group-hover:opacity-100 focus-visible:opacity-100",
          menu.open?.id === project.id ? "opacity-100" : "opacity-0",
        )}
      >
        <MoreHorizontal size={ICON.sm} />
      </Button>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("New agent session in {name}", { name: project.name })}
        title={t("New agent session")}
        onClick={onNewAgent}
        className="absolute top-1 right-1 rounded-sm text-foreground-dim opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
      >
        <Plus size={ICON.sm} />
      </Button>
    </div>
  );
}
