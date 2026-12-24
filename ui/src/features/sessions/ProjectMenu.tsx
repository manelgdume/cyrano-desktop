import { Check, ChevronDown, Folder, FolderOpen } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { useProjects } from "@/app/queries/projects";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuItem, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import { useAddProjectDialog } from "@/features/projects/useAddProjectDialog";
import type { Project } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";

/** The project a new session is for, in the composer. It can change until the session exists. */
export function ProjectMenu({ project }: { project: Project }) {
  const projects = useProjects().data ?? [];
  const goHome = useUi((ui) => ui.goHome);
  const createProject = useAddProjectDialog();
  const [open, setOpen] = useState(false);
  const pick = (action: () => void) => () => {
    setOpen(false);
    action();
  };
  return (
    <div className="relative min-w-0">
      <Button
        variant="ghost"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("Project: {name}", { name: project.name })}
        title={t("Project")}
        onClick={() => setOpen((wasOpen) => !wasOpen)}
        className="h-7.5 max-w-56 px-2 text-foreground-dim"
      >
        <Folder size={ICON.sm} className="shrink-0" />
        <span className="truncate">{project.name}</span>
        <ChevronDown size={ICON.xs} className="shrink-0 text-muted-foreground" />
      </Button>
      <DropdownMenu open={open} onClose={() => setOpen(false)} label={t("Project")} side="top">
        {projects.map((listed) => (
          <DropdownMenuItem
            key={listed.id}
            autoFocus={listed.id === project.id}
            icon={<Folder size={ICON.sm} />}
            shortcut={
              listed.id === project.id ? <Check size={ICON.sm} className="text-foreground" /> : undefined
            }
            onSelect={pick(() => goHome(listed.id))}
          >
            {listed.name}
          </DropdownMenuItem>
        ))}
        <DropdownMenuSeparator />
        <DropdownMenuItem icon={<FolderOpen size={ICON.sm} />} onSelect={pick(createProject.pick)}>
          {t("Open folder…")}
        </DropdownMenuItem>
      </DropdownMenu>
    </div>
  );
}
