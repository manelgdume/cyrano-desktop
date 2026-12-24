import { useState } from "react";
import type { Run } from "./repository/useGitCommand";

/** What the last action said, or why it failed, and whether one is under way. */
export function useActionReport() {
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<unknown>(null);
  /** Actions under way, not counting staging: its rows move at once. */
  const [working, setWorking] = useState(0);

  /** Clears what the last action said, then says what `action` returns, or why it failed. */
  const report: Run = async (action) => {
    setNotice(null);
    setError(null);
    try {
      setNotice((await action()) ?? null);
    } catch (failure) {
      setNotice(null);
      setError(failure);
    }
  };
  /** The same, keeping other actions off meanwhile. */
  const run: Run = async (action) => {
    setWorking((count) => count + 1);
    try {
      await report(action);
    } finally {
      setWorking((count) => count - 1);
    }
  };

  return { notice, setNotice, error, busy: working > 0, report, run };
}
