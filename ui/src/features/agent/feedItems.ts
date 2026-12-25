import type { Attachment, Block, Json, Message, ToolCall } from "@/ipc/api";
import { describe } from "./ToolCard";
import type { ShownCall } from "./toolCalls";
import { kindOfTool, PRESENT_PLAN } from "./tools";

type ToolUse = Extract<Block, { type: "tool_use" }>;

/** Where a plan stands: it can still be run or revised, something was asked after it, or a
 *  newer plan replaced it. */
export type PlanState = "open" | "settled" | "replaced";

/** One thing the feed shows. */
export type FeedItem = { key: string } & (
  | { type: "prompt"; messageId: string; text: string; attachments: Attachment[] }
  | { type: "text"; text: string }
  | { type: "thinking"; text: string; durationMs: number | null }
  | { type: "plan"; call: ToolCall; state: PlanState }
  | { type: "tool"; call: ShownCall }
  /** Small calls in a row, folded into one line. */
  | { type: "tools"; calls: ShownCall[] }
  /** From here on the model has this in place of what came before. */
  | { type: "compaction"; summary: string }
);

/** What the feed shows for the messages of a session and the calls they made, top to bottom. */
export function feedItems(sessionId: string, messages: Message[], toolCalls: ToolCall[]): FeedItem[] {
  const callById = new Map(toolCalls.map((call) => [call.toolUseId, call]));
  const images = imagesByCall(messages);
  const plan = latestPlan(messages);
  const items: FeedItem[] = [];
  let group: ShownCall[] = [];
  const closeGroup = () => {
    // Keyed by its first call's tool-use id, which a call keeps from the model's reply to its
    // stored record (its `id` changes then): the group stays mounted, and keeps its open
    // state, as it grows and as its calls land.
    if (group.length > 0) items.push({ type: "tools", key: `g-${group[0]!.toolUseId}`, calls: group });
    group = [];
  };
  const add = (item: FeedItem | null) => {
    closeGroup();
    if (item) items.push(item);
  };

  for (const message of messages) {
    if (message.role === "user") {
      const prompt = promptItem(message);
      if (prompt) add(prompt); // else tool results only: shown inside their cards
      continue;
    }
    message.blocks.forEach((block, index) => {
      const key = `${message.id}-${index}`;
      if (block.type !== "tool_use") return add(replyItem(key, block));
      const call: ShownCall = {
        ...(callById.get(block.id) ?? placeholder(sessionId, block)),
        images: images.get(block.id),
      };
      if (call.kind === "plan") {
        add({ type: "plan", key, call, state: block.id === plan?.id ? plan.state : "replaced" });
      } else if (describe(call).standalone) add({ type: "tool", key, call });
      else group.push(call);
    });
  }
  closeGroup();
  return items;
}

/** The pictures that tools gave, which come with their results. */
function imagesByCall(messages: Message[]): Map<string, Attachment[]> {
  const images = new Map<string, Attachment[]>();
  for (const block of messages.flatMap((message) => message.blocks))
    if (block.type === "tool_result" && block.attachments.length > 0)
      images.set(block.toolUseId, block.attachments);
  return images;
}

function promptItem({ id, blocks }: Message): FeedItem | null {
  const text = blocks
    .flatMap((block) => (block.type === "text" ? [block.text] : []))
    .join("\n")
    .trim();
  const attachments = blocks.flatMap((block) => (block.type === "attachment" ? [block.attachment] : []));
  if (!text && attachments.length === 0) return null;
  return { type: "prompt", key: id, messageId: id, text, attachments };
}

function replyItem(key: string, block: Block): FeedItem | null {
  if (block.type === "thinking")
    return { type: "thinking", key, text: block.text, durationMs: block.durationMs };
  if (block.type === "compaction") return { type: "compaction", key, summary: block.summary };
  if (block.type !== "text" || !block.text.trim()) return null;
  return { type: "text", key, text: block.text };
}

/** Whether the user asked something in it: tool results are sent as theirs too. */
export const hasPrompt = (message: Message) =>
  message.role === "user" &&
  message.blocks.some(
    (block) => block.type === "attachment" || (block.type === "text" && block.text.trim() !== ""),
  );

/** The newest `present_plan` call, and whether the user can still act on it (nothing asked since). */
function latestPlan(messages: Message[]): { id: string; state: PlanState } | null {
  let asked = false;
  for (const message of [...messages].reverse()) {
    asked ||= hasPrompt(message);
    const plan = message.blocks
      .filter((block): block is ToolUse => block.type === "tool_use" && block.name === PRESENT_PLAN)
      .at(-1);
    if (plan) return { id: plan.id, state: asked ? "settled" : "open" };
  }
  return null;
}

/** Placeholder until the backend reports the call (it follows the message right away). */
function placeholder(sessionId: string, block: ToolUse): ToolCall {
  return {
    id: block.id,
    sessionId,
    toolUseId: block.id,
    name: block.name,
    kind: kindOfTool(block.name),
    input: block.input,
    output: null,
    status: "pending",
    meta: null as Json,
    startedAt: "",
    finishedAt: null,
  };
}
