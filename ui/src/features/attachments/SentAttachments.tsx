import { useAttachment } from "@/app/queries/attachments";
import { dataUrl, kindOfSent } from "@/lib/attachments";
import { fade, motion } from "@/lib/motion";
import { cn } from "@/lib/utils";
import type { Attachment } from "@/ipc/api";
import { FileChip } from "./FileChip";

/** Pictures shown large; with more (a video sent as frames) they are thumbnails. */
const MAX_LARGE = 2;

/** The files of a prompt in the conversation: pictures to look at, the rest by name. */
export function SentAttachments({
  sessionId,
  attachments,
}: {
  sessionId: string;
  attachments: Attachment[];
}) {
  const small = attachments.filter((attachment) => attachment.kind === "image").length > MAX_LARGE;
  return (
    <div className="flex flex-wrap gap-2">
      {attachments.map((attachment) =>
        attachment.kind === "image" ? (
          <SentImage key={attachment.id} sessionId={sessionId} attachment={attachment} small={small} />
        ) : (
          <FileChip
            key={attachment.id}
            name={attachment.name}
            kind={kindOfSent(attachment)}
            size={attachment.size}
          />
        ),
      )}
    </div>
  );
}

function SentImage({
  sessionId,
  attachment,
  small,
}: {
  sessionId: string;
  attachment: Attachment;
  small: boolean;
}) {
  const file = useAttachment(sessionId, attachment.id);
  // Its file is gone: the name stays.
  if (file.isError) return <FileChip name={attachment.name} kind="image" size={attachment.size} />;
  // The height is the same before and after loading, so the feed does not jump.
  if (!file.data)
    return (
      <div className={cn("rounded-lg border border-border bg-card", small ? "h-14 w-20" : "h-32 w-40")} />
    );
  return (
    <motion.img
      {...fade}
      src={dataUrl({ mediaType: attachment.mediaType, data: file.data })}
      alt={attachment.name}
      title={attachment.name}
      className={cn("max-w-full rounded-lg border border-border object-contain", small ? "h-14" : "h-32")}
    />
  );
}
