import { useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { commands, type SessionHistory } from "@/ipc/api";
import { useLive } from "@/stores/live";
import { useUi } from "@/stores/ui";
import { filesOf } from "./attachments";
import { keys } from "./keys";
import { refreshSessions, upsertSession } from "./sessions";

const sentMessage = (queryClient: QueryClient, sessionId: string, messageId: string) =>
  queryClient
    .getQueryData<SessionHistory>(keys.history(sessionId))
    ?.messages.find((message) => message.id === messageId);

/** The files that rewinding to a prompt would take back. Asked again each time: anyone can edit them. */
export const useRewindFiles = (sessionId: string, messageId: string) =>
  useQuery({
    queryKey: keys.rewindFiles(sessionId, messageId),
    queryFn: () => commands.listRewindFilesCommand({ sessionId, messageId }),
    gcTime: 0,
    staleTime: 0,
  });

/** Back to before a prompt: files restored, conversation cut there. The prompt goes back
 *  to the session's input. */
export function useRewindSession() {
  const queryClient = useQueryClient();
  const putDraft = useLive((live) => live.putDraft);
  return useMutation({
    mutationFn: async (prompt: { sessionId: string; messageId: string }) => {
      // Read first: they leave with the prompt.
      const files = await filesOf(sentMessage(queryClient, prompt.sessionId, prompt.messageId));
      return { ...(await commands.rewindSessionCommand(prompt)), files };
    },
    onSuccess: ({ session, prompt, files }) => {
      upsertSession(queryClient, session);
      putDraft(session.id, prompt, files);
      return Promise.all([
        queryClient.invalidateQueries({ queryKey: keys.history(session.id) }),
        refreshSessions(queryClient, session.projectId),
      ]);
    },
  });
}

/** A new session with the conversation and files of another, from a prompt or as it is now.
 *  Opens it, with the prompt (if any) in its input. */
export function useForkSession() {
  const queryClient = useQueryClient();
  const putDraft = useLive((live) => live.putDraft);
  const openSession = useUi((ui) => ui.openSession);
  return useMutation({
    mutationFn: async ({ sessionId, messageId = null }: { sessionId: string; messageId?: string | null }) => {
      const files = messageId ? await filesOf(sentMessage(queryClient, sessionId, messageId)) : [];
      return { ...(await commands.forkSessionCommand({ sessionId, messageId })), files };
    },
    onSuccess: ({ session, prompt, files }) => {
      upsertSession(queryClient, session);
      if (prompt || files.length) putDraft(session.id, prompt ?? "", files);
      openSession(session.id);
    },
    // Also after a failure: a fork that could not be finished may have been listed meanwhile.
    onSettled: () => queryClient.invalidateQueries({ queryKey: keys.sessions }),
  });
}
