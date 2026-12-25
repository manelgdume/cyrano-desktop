import { create } from "zustand";
import type { AgentActivity } from "@/ipc/api";
import type { DraftFile } from "@/lib/attachments";

/** What the agent is writing right now, before the message is stored. */
export interface Stream {
  text: string;
  thinking: string;
  /** When the current thinking began (ms), to show "Thinking for Ns". */
  thinkingSince: number | null;
}

interface LiveState {
  streams: Record<string, Stream>;
  /** What an agent does instead of writing, until it writes again. */
  activities: Record<string, AgentActivity>;
  /** Terminals whose process ended, with the exit code. */
  exited: Record<string, number | null>;
  /** What to put in a session's input (a rewound or forked prompt), taken once shown. */
  drafts: Record<string, { text: string; files: DraftFile[] }>;
  appendDelta: (sessionId: string, kind: "text" | "thinking", text: string) => void;
  putDraft: (sessionId: string, text: string, files: DraftFile[]) => void;
  takeDraft: (sessionId: string) => void;
  /** What it had written of this reply is lost. */
  setActivity: (sessionId: string, activity: AgentActivity) => void;
  /** The reply is stored, or its run is over: nothing is being written or done. */
  clearStream: (sessionId: string) => void;
  setExited: (terminalId: string, code: number | null | undefined) => void;
}

const EMPTY: Stream = { text: "", thinking: "", thinkingSince: null };

function without<T>(record: Record<string, T>, id: string): Record<string, T> {
  if (!(id in record)) return record;
  const rest = { ...record };
  delete rest[id];
  return rest;
}

export const useLive = create<LiveState>()((set) => ({
  streams: {},
  activities: {},
  exited: {},
  drafts: {},
  putDraft: (sessionId, text, files) =>
    set((live) => ({ drafts: { ...live.drafts, [sessionId]: { text, files } } })),
  takeDraft: (sessionId) => set((live) => ({ drafts: without(live.drafts, sessionId) })),
  appendDelta: (sessionId, kind, text) =>
    set((live) => {
      const stream = live.streams[sessionId] ?? EMPTY;
      const next: Stream =
        kind === "text"
          ? { ...stream, text: stream.text + text }
          : {
              ...stream,
              thinking: stream.thinking + text,
              thinkingSince: stream.thinkingSince ?? Date.now(),
            };
      return {
        streams: { ...live.streams, [sessionId]: next },
        activities: without(live.activities, sessionId),
      };
    }),
  setActivity: (sessionId, activity) =>
    set((live) => ({
      streams: without(live.streams, sessionId),
      activities: { ...live.activities, [sessionId]: activity },
    })),
  clearStream: (sessionId) =>
    set((live) => ({
      streams: without(live.streams, sessionId),
      activities: without(live.activities, sessionId),
    })),
  setExited: (terminalId, code) =>
    set((live) => {
      const exited = { ...live.exited };
      if (code === undefined) delete exited[terminalId];
      else exited[terminalId] = code;
      return { exited };
    }),
}));
