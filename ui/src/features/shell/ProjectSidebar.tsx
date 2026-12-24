import { FolderPlus } from "lucide-react";
import { t } from "@/app/i18n";
import { useProjects } from "@/app/queries/projects";
import { useSessions } from "@/app/queries/sessions";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { useAddProjectDialog, useAddProjectError } from "@/features/projects/useAddProjectDialog";
import { useNewAgent } from "@/features/sessions/useNewAgent";
import { groupBy } from "@/lib/collections";
import { ICON } from "@/lib/icons";
import { ProjectGroup } from "./ProjectGroup";
import { RowMenus } from "./RowMenus";
import { useRowMenu } from "./useRowMenu";

/** The projects, each with its agent sessions. */
export function ProjectSidebar() {
  const projects = useProjects();
  const sessions = useSessions();
  const newAgent = useNewAgent();
  const createProject = useAddProjectDialog();
  const createProjectError = useAddProjectError();
  const menu = useRowMenu();
  const sessionsByProject = groupBy(sessions.data ?? [], (session) => session.projectId);

  return (
    <aside aria-label={t("Projects")} className="flex min-h-0 flex-1 flex-col overflow-hidden pb-2">
      <div className="group/head flex h-7 shrink-0 items-center pr-1 pl-2.5 text-xs text-muted-foreground">
        <span className="flex-1">{t("Projects")}</span>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("Add project")}
          onClick={createProject.pick}
          disabled={createProject.pending}
          className="opacity-0 group-hover/head:opacity-100 focus-visible:opacity-100"
        >
          <FolderPlus size={ICON.sm} />
        </Button>
      </div>

      <div className="-mx-1 flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto px-1">
        {projects.isSuccess && projects.data.length === 0 && (
          <p className="px-2.5 py-1.5 text-sm text-muted-foreground">
            {t("Add a folder to start working with agents.")}
          </p>
        )}
        {projects.data?.map((project) => (
          <ProjectGroup
            key={project.id}
            project={project}
            sessions={sessionsByProject.get(project.id) ?? []}
            menu={menu}
            onNewAgent={() => newAgent.create(project.id)}
          />
        ))}
        <ErrorMessage error={createProjectError} className="px-2.5 text-xs" />
      </div>
      <RowMenus menu={menu} />
    </aside>
  );
}
