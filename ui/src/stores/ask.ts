import { create } from "zustand";
import type { FilePatch } from "@/ipc/api";

export interface TextQuestion {
  title: string;
  /** What the text is for. */
  body?: string;
  /** Text already written, to keep or change. */
  value?: string;
  placeholder?: string;
  /** What the confirming button says. */
  action: string;
  /** Can be left blank. */
  optional?: boolean;
}

export interface Choice {
  value: string;
  label: string;
  hint?: string;
  /** Shown, but not to be picked: `hint` says why. */
  disabled?: boolean;
}

export interface ChoiceQuestion {
  title: string;
  placeholder: string;
  /** What it says when there is nothing to pick. */
  empty: string;
  choices: Choice[] | Promise<Choice[]>;
  /** Offers what was typed when no choice is called that: the text of that row. */
  create?: (typed: string) => string;
}

export interface Picked {
  value: string;
  /** It is what was typed, and not one of the choices. */
  created: boolean;
}

type Asked =
  | (TextQuestion & { type: "text"; id: number; answer: (text: string | null) => void })
  | (ChoiceQuestion & { type: "choice"; id: number; answer: (picked: Picked | null) => void });

export type AskedText = Extract<Asked, { type: "text" }>;
export type AskedChoice = Extract<Asked, { type: "choice" }>;

interface AskState {
  asked: Asked | null;
  /** Changes on show, such as a stash's. */
  patch: { title: string; files: Promise<FilePatch[]> } | null;
}

export const useAsk = create<AskState>()(() => ({ asked: null, patch: null }));

let last = 0;

/** Asks for a line of text; `null` when dismissed. */
export function promptText(question: TextQuestion): Promise<string | null> {
  useAsk.getState().asked?.answer(null);
  return new Promise((resolve) => {
    const answer = (text: string | null) => {
      useAsk.setState({ asked: null });
      resolve(text);
    };
    useAsk.setState({ asked: { ...question, type: "text", id: ++last, answer } });
  });
}

/** Asks to pick one from a searchable list; `null` when dismissed. */
export function pickOne(question: ChoiceQuestion): Promise<Picked | null> {
  useAsk.getState().asked?.answer(null);
  return new Promise((resolve) => {
    const answer = (picked: Picked | null) => {
      useAsk.setState({ asked: null });
      resolve(picked);
    };
    useAsk.setState({ asked: { ...question, type: "choice", id: ++last, answer } });
  });
}

export const showPatch = (title: string, files: Promise<FilePatch[]>) =>
  useAsk.setState({ patch: { title, files } });
export const closePatch = () => useAsk.setState({ patch: null });
