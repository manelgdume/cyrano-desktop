import { useAddProject } from "@/app/queries/projects";
import { useUi } from "@/stores/ui";

/** Registers a folder as a project and goes to it. */
export function useOpenProject() {
  const add = useAddProject();
  const expand = useUi((ui) => ui.expandProject);
  const goHome = useUi((ui) => ui.goHome);

  return {
    async open(path: string) {
      const project = await add.mutateAsync(path);
      expand(project.id);
      goHome(project.id);
      return project;
    },
  };
}
