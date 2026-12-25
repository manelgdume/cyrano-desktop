import type { Attachment, ToolCall } from "@/ipc/api";

/** Being written by the model, or running. One that waits for permission is not. */
export const isInProgress = (call: ToolCall) => call.status === "pending" || call.status === "running";

/** A call as the feed shows it, with the pictures it gave. */
export type ShownCall = ToolCall & { images?: Attachment[] };
