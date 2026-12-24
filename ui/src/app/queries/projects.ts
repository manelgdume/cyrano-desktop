import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";
import { commands } from "@/ipc/api";
import { keys } from "./keys";

export const useProjects = () =>
  useQuery({
    queryKey: keys.projects,
    queryFn: () => commands.listProjectsCommand().then((response) => response.projects),
  });

/** The project with that id, once the projects are loaded. */
export const useProject = (id: string | null | undefined) =>
  useProjects().data?.find((project) => project.id === id);

/** Gives the name of a project by its id; blank when there is none. */
export function useProjectName() {
  const { data } = useProjects();
  return useCallback((id: string) => data?.find((project) => project.id === id)?.name ?? "", [data]);
}

export function useAddProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (path: string) =>
      commands.createProjectCommand({ path }).then((response) => response.project),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: keys.projects }),
  });
}
