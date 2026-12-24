import type { ClipboardEvent } from "react";
import { t } from "@/app/i18n";
import { MAX_FILES, readDraftFile } from "@/features/attachments/files";
import { useFileDrop } from "@/features/attachments/useFileDrop";
import { errorMessage } from "@/ipc/api";
import type { Drafts } from "./useDrafts";

/** Attaches files to the draft on screen: picked, pasted or dropped on the window. */
export function useAddFiles({ key, draft, update }: Drafts) {
  const addFiles = async (picked: File[]) => {
    if (!picked.length) return;
    const room = MAX_FILES - draft.files.length;
    const tooMany = picked.length > room;
    update(key, {
      error: tooMany ? t("A message takes up to {count} files.", { count: MAX_FILES }) : null,
    });
    for (const file of picked.slice(0, room)) {
      try {
        const read = await readDraftFile(file);
        update(key, ({ files }) => ({ files: [...files, read] }));
      } catch (failure) {
        update(key, { error: errorMessage(failure) });
      }
    }
  };

  const dropping = useFileDrop((dropped) => void addFiles(dropped));

  const onPaste = (event: ClipboardEvent) => {
    const pasted = [...event.clipboardData.files];
    // Word and Excel copy a picture of the text along with it: the text is what is wanted.
    if (!pasted.length || event.clipboardData.types.includes("text/plain")) return;
    event.preventDefault();
    void addFiles(pasted);
  };

  return { addFiles, onPaste, dropping };
}
