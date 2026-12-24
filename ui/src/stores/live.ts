import { create } from "zustand";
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
  /** Terminals whose process ended, with the exit code. */
  exited: Record<string, number | null>;
  /** What to put in a session's input (a rewound or forked prompt), taken once shown. */
  drafts: Record<string, { text: string; files: DraftFile[] }>;
  appendDelta: (sessionId: string, kind: "text" | "thinking", text: string) => void;
  putDraft: (sessionId: string, text: string, files: DraftFile[]) => void;
  takeDraft: (sessionId: string) => void;
  clearStream: (sessionId: string) => void;
  setExited: (terminalId: string, code: number | null | undefined) => void;
}

const EMPTY: Stream = { text: "", thinking: "", thinkingSince: null };

export const useLive = create<LiveState>()((set) => ({
  streams: {},
  exited: {},
  drafts: {},
  putDraft: (sessionId, text, files) =>
    set((live) => ({ drafts: { ...live.drafts, [sessionId]: { text, files } } })),
  takeDraft: (sessionId) =>
    set((live) => {
      if (!(sessionId in live.drafts)) return live;
      const drafts = { ...live.drafts };
      delete drafts[sessionId];
      return { drafts };
    }),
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
      return { streams: { ...live.streams, [sessionId]: next } };
    }),
  clearStream: (sessionId) =>
    set((live) => {
      if (!live.streams[sessionId]) return live;
      const streams = { ...live.streams };
      delete streams[sessionId];
      return { streams };
    }),
  setExited: (terminalId, code) =>
    set((live) => {
      const exited = { ...live.exited };
      if (code === undefined) delete exited[terminalId];
      else exited[terminalId] = code;
      return { exited };
    }),
}));
