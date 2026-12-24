import { useMutation, useMutationState } from "@tanstack/react-query";
import { open } from "@tauri-apps/plugin-dialog";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { useUi } from "@/stores/ui";
import { useOpenProject } from "./useOpenProject";

/** "Add project" / "Open folder…": native folder picker, then register the project. The sidebar
 *  says why when it fails, whichever button started it, so it opens for that. */
export function useAddProjectDialog() {
  const project = useOpenProject();
  const showSidebar = useUi((ui) => ui.showLeft);
  const add = useMutation({
    mutationKey: keys.addProject,
    mutationFn: async () => {
      const path = await open({ directory: true, multiple: false, title: t("Add project") });
      if (typeof path === "string") await project.open(path);
    },
    onError: showSidebar,
  });
  return { pending: add.isPending, pick: () => add.mutate() };
}

/** Why the last project could not be added, if it couldn't. */
export function useAddProjectError(): unknown {
  const errors = useMutationState({
    filters: { mutationKey: keys.addProject },
    select: (mutation) => mutation.state.error,
  });
  return errors.at(-1) ?? null;
}
