import { useState } from "react";
import { useHistory, useSessions } from "@/app/queries/sessions";
import type { Session } from "@/ipc/api";
import { useUi } from "@/stores/ui";
import { isEmptySession } from "./status";

/** Whether the screen is that of a new session: there is none yet, or it has no prompt (it could
 *  not be sent, or was taken back). */
export function useLanding(session?: Session) {
  const file = useUi((ui) => ui.file);
  const activeId = useUi((ui) => ui.activeId);
  const sessionsLoaded = useSessions().isSuccess;
  const messages = useHistory(session?.id).data?.messages;

  // The session that was open the last time is not on the list until the list loads.
  const loading = !!activeId && !sessionsLoaded;
  const unstarted = session ? isEmptySession(session) && !messages?.length : !loading;
  const landing = unstarted && !file;

  /** The session on screen, if it was new when it came. */
  const [newId, setNewId] = useState<string | null>(null);
  const sessionId = session?.id ?? null;
  if (landing && newId !== sessionId) setNewId(sessionId);
  if (!landing && newId !== null && (newId !== sessionId || file)) setNewId(null);

  return {
    landing,
    /** Its first prompt was just sent from here. */
    launched: !landing && newId !== null && newId === sessionId,
  };
}
