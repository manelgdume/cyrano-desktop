import { create } from "zustand";

export interface Question {
  title: string;
  /** What happens, and whether it can be undone. */
  body: string;
  /** What the confirming button says. */
  action: string;
}

interface ConfirmState {
  asked: (Question & { answer: (yes: boolean) => void }) | null;
}

export const useConfirm = create<ConfirmState>()(() => ({ asked: null }));

/**
 * Asks before something that can't be undone; resolves to `false` when dismissed. Used instead
 * of `window.confirm`, which Tauri replaces with an async one: its promise is always truthy, so
 * `if (window.confirm(…))` went ahead without waiting for the answer.
 */
export function confirm(question: Question): Promise<boolean> {
  useConfirm.getState().asked?.answer(false);
  return new Promise((resolve) => {
    useConfirm.setState({
      asked: {
        ...question,
        answer: (yes) => {
          useConfirm.setState({ asked: null });
          resolve(yes);
        },
      },
    });
  });
}
