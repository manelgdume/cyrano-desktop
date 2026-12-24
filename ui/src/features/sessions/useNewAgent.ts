import { useUi } from "@/stores/ui";
import { useOnScreen } from "./useOnScreen";

/** Opens the screen of a new session, in `projectId` or in the project of what's on screen. The
 *  session itself is made when its first prompt is sent. */
export function useNewAgent() {
  const onScreen = useOnScreen();
  const goHome = useUi((ui) => ui.goHome);
  return {
    canCreate: onScreen.hasProjects,
    create: (projectId?: string) => goHome(projectId ?? onScreen.read().projectId),
  };
}
