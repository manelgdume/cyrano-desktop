import { useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import {
  commands,
  type AgentRun,
  type Message,
  type Session,
  type SessionChanges,
  type SessionHistory,
  type StoredSession,
} from "@/ipc/api";
import { toSession, withRun, withStored } from "@/ipc/session";
import { upsertById } from "@/lib/collections";
import { keys } from "./keys";

export const useSessions = () =>
  useQuery({
    queryKey: keys.sessions,
    queryFn: () => commands.listSessionsCommand().then((response) => response.sessions.map(toSession)),
  });

/** The session with that id, once the sessions are loaded. */
export const useSession = (id: string | null | undefined) =>
  useSessions().data?.find((session) => session.id === id);

export const useInbox = () =>
  useQuery({
    queryKey: keys.inbox,
    queryFn: () => commands.listInboxCommand().then((response) => response.sessions.map(toSession)),
  });

export const useHistory = (sessionId: string | undefined) =>
  useQuery({
    queryKey: keys.history(sessionId ?? ""),
    queryFn: () => commands.getSessionHistoryCommand({ sessionId: sessionId! }),
    enabled: !!sessionId,
    staleTime: Infinity,
  });

/** Puts a session (new or changed) into the cached list; archived ones leave it. */
export function upsertSession(queryClient: QueryClient, stored: StoredSession) {
  queryClient.setQueryData<Session[]>(keys.sessions, (list) => {
    if (!list) return list;
    if (stored.archived) return list.filter((other) => other.id !== stored.id);
    const listed = list.find((other) => other.id === stored.id);
    return upsertById(list, withStored(stored, listed));
  });
}

/** Shows how a run is in the session it is the last of. */
export function applyRun(queryClient: QueryClient, run: AgentRun) {
  queryClient.setQueryData<Session[]>(keys.sessions, (list) =>
    list?.map((session) => (session.id === run.sessionId ? withRun(session, run) : session)),
  );
}

export function patchHistory(
  queryClient: QueryClient,
  sessionId: string,
  change: (history: SessionHistory) => SessionHistory,
) {
  const key = keys.history(sessionId);
  if (queryClient.getQueryData(key))
    queryClient.setQueryData<SessionHistory>(key, (history) => (history ? change(history) : history));
  else void queryClient.invalidateQueries({ queryKey: key });
}

/** Shows a message as soon as it is sent, unless its event got here first. */
export function addSentMessage(queryClient: QueryClient, message: Message) {
  patchHistory(queryClient, message.sessionId, (history) =>
    history.messages.some((other) => other.id === message.id)
      ? history
      : { ...history, messages: [...history.messages, message] },
  );
  void queryClient.invalidateQueries({ queryKey: keys.sessions });
}

/** The lists of sessions and terminals and the project's git, after a session was deleted,
 *  archived or rewound. */
export function refreshSessions(queryClient: QueryClient, projectId: string) {
  return Promise.all([
    queryClient.invalidateQueries({ queryKey: keys.sessions }),
    queryClient.invalidateQueries({ queryKey: keys.inbox }),
    queryClient.invalidateQueries({ queryKey: keys.terminals }),
    queryClient.invalidateQueries({ queryKey: keys.git(projectId) }),
  ]);
}

export function useStartAgentSession() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (request: { projectId: string; title?: string | null; baseBranch?: string | null }) =>
      commands
        .startAgentSessionCommand({
          projectId: request.projectId,
          title: request.title ?? null,
          baseBranch: request.baseBranch ?? null,
        })
        .then((response) => response.session),
    onSuccess: (session) => {
      upsertSession(queryClient, session);
      return queryClient.invalidateQueries({ queryKey: keys.sessions });
    },
  });
}

export function useArchiveSession() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (session: Session) => commands.archiveSessionCommand({ sessionId: session.id }),
    onSuccess: (_archived, session) => refreshSessions(queryClient, session.projectId),
  });
}

export function useUpdateSession() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, ...changes }: { id: string } & SessionChanges) =>
      commands.updateSessionCommand({ sessionId: id, ...changes }).then((response) => response.session),
    onSuccess: (session) => upsertSession(queryClient, session),
  });
}
