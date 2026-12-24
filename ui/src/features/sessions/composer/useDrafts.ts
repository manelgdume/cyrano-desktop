import { useEffect, useState } from "react";
import type { DraftFile } from "@/lib/attachments";
import type { Session } from "@/ipc/api";
import { useLive } from "@/stores/live";

export interface Draft {
  text: string;
  files: DraftFile[];
  /** Why it could not be sent, or a file not attached. */
  error: string | null;
}

type DraftChange = Partial<Draft> | ((draft: Draft) => Partial<Draft>);

export const EMPTY_DRAFT: Draft = { text: "", files: [], error: null };

/** Where the landing's draft is kept, among the sessions' ones. */
const LANDING = "landing";

export type Drafts = ReturnType<typeof useDrafts>;

/** What is written in the input and not sent yet. One composer serves every session: each keeps
 *  its own unsent text, files and error. */
export function useDrafts(session?: Session) {
  const [drafts, setDrafts] = useState<Record<string, Draft>>({});
  const update = (key: string, change: DraftChange) =>
    setDrafts((all) => {
      const draft = all[key] ?? EMPTY_DRAFT;
      return { ...all, [key]: { ...draft, ...(typeof change === "function" ? change(draft) : change) } };
    });

  // A rewound or forked prompt comes back here, to edit and send again.
  const pendingDraft = useLive((live) => (session ? live.drafts[session.id] : undefined));
  const takeDraft = useLive((live) => live.takeDraft);
  useEffect(() => {
    if (!session || pendingDraft === undefined) return;
    update(session.id, { text: pendingDraft.text, files: pendingDraft.files });
    takeDraft(session.id);
  }, [session, pendingDraft, takeDraft]);

  /** The one on screen. */
  const key = session?.id ?? LANDING;
  return { key, draft: drafts[key] ?? EMPTY_DRAFT, update };
}
