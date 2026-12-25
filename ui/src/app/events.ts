import type { QueryClient } from "@tanstack/react-query";
import { useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import {
  events,
  type BackendEvent,
  type BackendEventName,
  type BackendEventPayload,
  type Session,
} from "@/ipc/api";
import { useLive } from "@/stores/live";
import { pushOutput } from "@/stores/terminalOutput";
import { upsertById } from "@/lib/collections";
import { keys } from "./queries/keys";
import { applyRun, patchHistory, upsertSession } from "./queries/sessions";
import { refreshGit } from "./queries/git";
import { markTerminalEnded } from "./queries/terminals";

type Handlers = {
  [K in BackendEventName]: (queryClient: QueryClient, event: BackendEventPayload<K>) => void;
};

/** What each backend event changes in the query cache and the live store. */
const handlers: Handlers = {
  sessionUpdatedEventResponse: (queryClient, { session }) => {
    const before = queryClient
      .getQueryData<Session[]>(keys.sessions)
      ?.find((candidate) => candidate.id === session.id);
    upsertSession(queryClient, session);
    // The worktree appears when the first run starts: git now reads another folder.
    if (before && before.worktreePath !== session.worktreePath)
      void queryClient.invalidateQueries({ queryKey: keys.git(session.projectId) });
    void queryClient.invalidateQueries({ queryKey: keys.inbox });
  },
  agentRunUpdatedEventResponse: (queryClient, { run }) => {
    applyRun(queryClient, run);
    if (run.status !== "running") useLive.getState().clearStream(run.sessionId);
    void queryClient.invalidateQueries({ queryKey: keys.inbox });
  },
  assistantDeltaEventResponse: (_qc, delta) =>
    useLive.getState().appendDelta(delta.sessionId, delta.kind, delta.text),
  agentActivityChangedEventResponse: (_qc, { sessionId, activity }) =>
    useLive.getState().setActivity(sessionId, activity),
  messageAddedEventResponse: (queryClient, { message }) => {
    patchHistory(queryClient, message.sessionId, (history) => ({
      ...history,
      messages: upsertById(history.messages, message),
    }));
    if (message.role === "assistant") useLive.getState().clearStream(message.sessionId);
  },
  toolCallUpdatedEventResponse: (queryClient, { call }) =>
    patchHistory(queryClient, call.sessionId, (history) => ({
      ...history,
      toolCalls: upsertById(history.toolCalls, call),
    })),
  permissionRequestedEventResponse: (queryClient, { request }) =>
    patchHistory(queryClient, request.sessionId, (history) => ({
      ...history,
      pending: upsertById(history.pending, request),
    })),
  permissionResolvedEventResponse: (queryClient, resolved) =>
    patchHistory(queryClient, resolved.sessionId, (history) => ({
      ...history,
      pending: history.pending.filter((request) => request.id !== resolved.requestId),
    })),
  changesUpdatedEventResponse: (queryClient, change) => refreshGit(queryClient, change.projectId),
  terminalOutputEventResponse: (_qc, output) => pushOutput(output.terminalId, output.data),
  terminalExitedEventResponse: (queryClient, { terminalId, code }) => {
    useLive.getState().setExited(terminalId, code);
    markTerminalEnded(queryClient, terminalId);
  },
  pluginsUpdatedEventResponse: (queryClient) =>
    void queryClient.invalidateQueries({ queryKey: keys.plugins }),
};

/** Folds one backend event into the query cache and the live store. */
export function applyEvent(queryClient: QueryClient, event: BackendEvent) {
  (handlers[event.name] as (queryClient: QueryClient, payload: BackendEvent["payload"]) => void)(
    queryClient,
    event.payload,
  );
}

/** Subscribes to every backend event for the lifetime of the app (Tauri only). */
export function useBackendEvents() {
  const queryClient = useQueryClient();
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let unlisten: (() => void)[] = [];
    let cancelled = false;
    const names = Object.keys(handlers) as BackendEventName[];
    void Promise.all(
      names.map((name) =>
        (events[name].listen as (listener: (event: { payload: unknown }) => void) => Promise<() => void>)(
          (event) => applyEvent(queryClient, { name, payload: event.payload } as BackendEvent),
        ),
      ),
    ).then((unlisteners) => (cancelled ? unlisteners.forEach((stop) => stop()) : (unlisten = unlisteners)));
    return () => {
      cancelled = true;
      unlisten.forEach((stop) => stop());
    };
  }, [queryClient]);
}
