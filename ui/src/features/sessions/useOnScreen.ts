import { useProjects } from "@/app/queries/projects";
import { useSessions } from "@/app/queries/sessions";
import { useUi } from "@/stores/ui";

/** The session and project a new agent or terminal starts from. `read` looks when it is called,
 *  not when the component rendered: the selection may have just changed. */
export function useOnScreen() {
  const projects = useProjects();
  const sessions = useSessions();
  return {
    hasProjects: (projects.data?.length ?? 0) > 0,
    read() {
      const { activeId, homeProjectId } = useUi.getState();
      const session = sessions.data?.find((candidate) => candidate.id === activeId);
      return { session, projectId: session?.projectId ?? homeProjectId ?? projects.data?.[0]?.id };
    },
  };
}
