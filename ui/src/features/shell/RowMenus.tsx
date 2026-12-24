import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { Archive, FolderOpen, GitFork, Plus, SquarePen, Trash2 } from "lucide-react";
import { createPortal } from "react-dom";
import { t } from "@/app/i18n";
import { useProject } from "@/app/queries/projects";
import { useForkSession } from "@/app/queries/rewindAndFork";
import { useArchiveSession, useSession } from "@/app/queries/sessions";
import { DropdownMenu, DropdownMenuItem, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import { useNewAgent } from "@/features/sessions/useNewAgent";
import type { Project, Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";
import type { RowMenu } from "./useRowMenu";

/** What can be done with the session or the project whose menu is open. */
export function RowMenus({ menu: { open, close } }: { menu: RowMenu }) {
  const session = useSession(open?.kind === "session" ? open.id : null);
  const project = useProject(open?.kind === "project" ? open.id : null);
  return createPortal(
    <>
      <DropdownMenu
        open={!!session}
        onClose={close}
        label={t("Session")}
        at={open ?? undefined}
        className="w-52"
      >
        {session && <SessionMenu session={session} close={close} />}
      </DropdownMenu>
      <DropdownMenu
        open={!!project}
        onClose={close}
        label={t("Project")}
        at={open ?? undefined}
        className="w-52"
      >
        {project && <ProjectMenu project={project} close={close} />}
      </DropdownMenu>
    </>,
    document.body,
  );
}

function SessionMenu({ session, close }: { session: Session; close: () => void }) {
  const { openSession, forgetSession, askDelete } = useUi();
  const archive = useArchiveSession();
  const fork = useForkSession();
  const pick = (action: () => void) => () => {
    close();
    action();
  };
  return (
    <>
      <DropdownMenuItem
        autoFocus
        icon={<SquarePen size={ICON.sm} />}
        onSelect={pick(() => openSession(session.id))}
      >
        {t("Open")}
      </DropdownMenuItem>
      <DropdownMenuItem
        icon={<GitFork size={ICON.sm} />}
        onSelect={pick(() => fork.mutate({ sessionId: session.id }))}
      >
        {t("Fork")}
      </DropdownMenuItem>
      <DropdownMenuItem
        icon={<Archive size={ICON.sm} />}
        onSelect={pick(() => void archive.mutateAsync(session).then(() => forgetSession(session.id)))}
      >
        {t("Archive")}
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem
        variant="destructive"
        icon={<Trash2 size={ICON.sm} />}
        onSelect={pick(() => askDelete(session.id))}
      >
        {t("Delete session…")}
      </DropdownMenuItem>
    </>
  );
}

function ProjectMenu({ project, close }: { project: Project; close: () => void }) {
  const askRemoveProject = useUi((ui) => ui.askRemoveProject);
  const newAgent = useNewAgent();
  const pick = (action: () => void) => () => {
    close();
    action();
  };
  return (
    <>
      <DropdownMenuItem
        autoFocus
        icon={<Plus size={ICON.sm} />}
        onSelect={pick(() => newAgent.create(project.id))}
      >
        {t("New agent")}
      </DropdownMenuItem>
      <DropdownMenuItem
        icon={<FolderOpen size={ICON.sm} />}
        onSelect={pick(() => void revealItemInDir(project.rootPath))}
      >
        {t("Reveal in folder")}
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem
        variant="destructive"
        icon={<Trash2 size={ICON.sm} />}
        onSelect={pick(() => askRemoveProject(project.id))}
      >
        {t("Remove project…")}
      </DropdownMenuItem>
    </>
  );
}
