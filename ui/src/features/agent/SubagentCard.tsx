import { useState } from "react";
import { t } from "@/app/i18n";
import { useHistory } from "@/app/queries/sessions";
import type { ToolCall } from "@/ipc/api";
import { Disclosure } from "./Disclosure";
import { feedItems } from "./feedItems";
import { FeedStep, isStep } from "./FeedStep";
import { Markdown } from "./Markdown";
import { describe, StatusStat } from "./ToolCard";

/** A subagent on one line: its task and what it is doing now. It unfolds to all it did. */
export function SubagentCard({ call }: { call: ToolCall }) {
  const [open, setOpen] = useState(false);
  const described = describe(call);
  const started = call.status !== "pending";
  // The session of a subagent has the id of the call that started it.
  const history = useHistory(started && (open || call.status === "running") ? call.id : undefined);
  const { messages = [], toolCalls = [] } = history.data ?? {};
  const steps = feedItems(call.id, messages, toolCalls).filter(isStep);
  const last = call.status === "running" ? toolCalls.at(-1) : undefined;
  // What it did is not there in a fork, and why it did not finish is only in its result.
  const result = history.isSuccess && (steps.length === 0 || call.status === "error") ? call.output : null;

  return (
    <Disclosure
      open={open}
      onToggle={() => setOpen((wasOpen) => !wasOpen)}
      summary={
        <>
          <span className="shrink-0">{t(described.verb)}</span>
          <span className="min-w-0 truncate text-foreground-dim">{described.target}</span>
          {last && <Activity call={last} />}
          <StatusStat call={call} described={described} />
        </>
      }
    >
      {started && (
        <div className="flex max-h-120 flex-col gap-3 overflow-y-auto text-sm">
          {steps.map((item) => (
            <FeedStep key={item.key} item={item} />
          ))}
          {result && <Markdown text={result} />}
        </div>
      )}
    </Disclosure>
  );
}

/** The last thing it did, or is doing. */
function Activity({ call }: { call: ToolCall }) {
  const { verb, target } = describe(call);
  return (
    <span className="min-w-0 truncate text-foreground-faint">
      {t(verb)} <span className="font-mono text-xs">{target}</span>
    </span>
  );
}
