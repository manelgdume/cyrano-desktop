import type { Attachment } from "@/ipc/api";

/** What a file is to the models: PDFs are documents not every one takes. */
export type FileKind = "image" | "pdf" | "video" | "document";

/** A file in the input, not sent yet. */
export interface DraftFile {
  id: string;
  name: string;
  kind: FileKind;
  mediaType: string;
  /** In bytes. */
  size: number;
  /** The contents, in base64. */
  data: string;
}

/** The kind of a file that was sent. */
export const kindOfSent = (attachment: Attachment): FileKind =>
  attachment.mediaType === "application/pdf" ? "pdf" : attachment.kind;

export const dataUrl = (file: Pick<DraftFile, "mediaType" | "data">) =>
  `data:${file.mediaType};base64,${file.data}`;
