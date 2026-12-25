import { CompactionNote } from "./CompactionNote";
import type { FeedItem } from "./feedItems";
import { Markdown } from "./Markdown";
import { ThinkingBlock } from "./ThinkingBlock";
import { ToolCard, ToolGroup } from "./ToolCard";

/** What an agent says and does, the same for a session's agent and a subagent. */
export type Step = Extract<FeedItem, { type: "text" | "thinking" | "tool" | "tools" | "compaction" }>;

export const isStep = (item: FeedItem): item is Step => item.type !== "prompt" && item.type !== "plan";

export function FeedStep({ item }: { item: Step }) {
  switch (item.type) {
    case "text":
      return <Markdown text={item.text} />;
    case "thinking":
      return <ThinkingBlock text={item.text} durationMs={item.durationMs} />;
    case "tool":
      return <ToolCard call={item.call} />;
    case "tools":
      return <ToolGroup calls={item.calls} />;
    case "compaction":
      return <CompactionNote summary={item.summary} />;
  }
}
