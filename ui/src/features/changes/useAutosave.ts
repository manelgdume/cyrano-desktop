import { useEffect, useRef, useState } from "react";
import { AUTOSAVE_MS } from "@/lib/autosave";

export type Autosave = ReturnType<typeof useAutosave>;

/** Draft of a file that writes itself to disk shortly after typing stops, on blur, on Ctrl+S
 *  and when the file is closed. A refetch of the file never overwrites unsaved typing. */
export function useAutosave({
  path,
  content,
  enabled,
  save,
}: {
  path: string;
  content: string | null;
  enabled: boolean;
  save: (path: string, text: string) => Promise<unknown>;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [savedOnce, setSavedOnce] = useState(false);
  const [error, setError] = useState<unknown>(null);
  /** What the file on disk holds, as far as we know. */
  const disk = useRef<string | null>(null);
  const failed = useRef<string | null>(null);
  const inFlight = useRef(false);
  const saveRef = useRef(save);
  saveRef.current = save;
  // Values of the last committed render, read when the file closes (before the next render's
  // effects run, so they still belong to the file being left).
  const latest = useRef({ path, draft, enabled });
  useEffect(() => {
    latest.current = { path, draft, enabled };
  });

  // A new file starts clean.
  useEffect(() => {
    setDraft(null);
    setSavedOnce(false);
    setError(null);
    disk.current = null;
    failed.current = null;
  }, [path]);

  // Take the file's content unless the user has typed over it.
  useEffect(() => {
    if (content === null) return;
    setDraft((typed) => (typed === null || typed === disk.current ? content : typed));
    disk.current = content;
  }, [content]);

  const dirty = enabled && draft !== null && draft !== disk.current;

  const write = async (text: string) => {
    if (inFlight.current || text === disk.current) return;
    inFlight.current = true;
    setSaving(true);
    try {
      await saveRef.current(path, text);
      disk.current = text;
      failed.current = null;
      setError(null);
      setSavedOnce(true);
    } catch (failure) {
      failed.current = text;
      setError(failure);
    } finally {
      inFlight.current = false;
      setSaving(false);
    }
  };

  // Debounced save; runs again once a save lands if the user kept typing meanwhile.
  useEffect(() => {
    if (!dirty || saving || draft === null || draft === failed.current) return;
    const timer = setTimeout(() => void write(draft), AUTOSAVE_MS);
    return () => clearTimeout(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [draft, dirty, saving]);

  // Closing the file or switching to another writes what is left.
  useEffect(
    () => () => {
      const { path: file, draft: text, enabled: wasEnabled } = latest.current;
      if (wasEnabled && text !== null && text !== disk.current && !inFlight.current)
        void saveRef.current(file, text).catch(() => {});
    },
    [path],
  );

  return {
    draft,
    dirty,
    saving,
    savedOnce,
    error,
    change: (text: string) => {
      setDraft(text);
      if (error) setError(null);
      failed.current = null;
    },
    flush: () => {
      if (dirty && draft !== null) void write(draft);
    },
  };
}
