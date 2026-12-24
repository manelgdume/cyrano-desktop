import { useQuery } from "@tanstack/react-query";
import { commands, type Message } from "@/ipc/api";
import { kindOfSent, type DraftFile } from "@/lib/attachments";
import { keys } from "./keys";

/** The contents of a sent file, in base64. They never change. */
export function useAttachment(sessionId: string, attachmentId: string) {
  return useQuery({
    queryKey: keys.attachment(sessionId, attachmentId),
    queryFn: () =>
      commands.getAttachmentCommand({ sessionId, attachmentId }).then((response) => response.data),
    staleTime: Infinity,
    retry: false,
  });
}

/** The files of a sent prompt, to put back in the input. One whose contents are gone is left out. */
export async function filesOf(message: Message | undefined): Promise<DraftFile[]> {
  if (!message) return [];
  const files = await Promise.all(
    message.blocks.map(async (block): Promise<DraftFile | null> => {
      if (block.type !== "attachment") return null;
      const { id, name, mediaType, size } = block.attachment;
      try {
        const { data } = await commands.getAttachmentCommand({
          sessionId: message.sessionId,
          attachmentId: id,
        });
        return { id, name, kind: kindOfSent(block.attachment), mediaType, size, data };
      } catch {
        return null;
      }
    }),
  );
  return files.filter((file) => file !== null);
}
