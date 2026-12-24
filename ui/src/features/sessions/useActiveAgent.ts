import { useSession } from "@/app/queries/sessions";
import { useUi } from "@/stores/ui";

/** The agent session on screen; none on the landing. */
export const useActiveAgent = () => useSession(useUi((ui) => ui.activeId));
