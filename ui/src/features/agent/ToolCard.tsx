import { LoaderCircle } from "lucide-react";
import { useEffect, useState } from "react";
import { formatTokens } from "@/lib/format";
import { ICON } from "@/lib/icons";
import { AnimatePresence, Row } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { DiffView, toHunks } from "@/components/diff-view";
import { field, asNumber, asString, type ToolCall } from "@/ipc/api";
import { msg, t } from "@/app/i18n";
import { SentAttachments } from "@/features/attachments/SentAttachments";
import { Disclosure } from "./Disclosure";
import { countDone, readTasks } from "./tasks";
import { isInProgress, type ShownCall } from "./toolCalls";
import { GREP, STOP_COMMAND, type ToolKind } from "./tools";

interface Described {
  verb: string;
  target: string;
  stat?: string;
  statTone?: "ok" | "bad" | "muted";
  /** Edits, commands and subagents get a line of their own, not folded into a group. */
  standalone: boolean;
}

/** Verb (marked with `msg`, translated where shown), target and stat for a tool call. */
export function describe(call: ToolCall): Described {
  const meta = call.meta;
  const input = call.input;
  const get = (key: string) => asString(field(meta, key)) ?? asString(field(input, key)) ?? "";
  switch (call.kind) {
    case "read": {
      const lines = asNumber(field(meta, "lines"));
      return {
        verb: msg("Read"),
        target: get("path"),
        stat: lines != null ? t("{lines} lines", { lines }) : undefined,
        standalone: false,
      };
    }
    case "list": {
      const entries = asNumber(field(meta, "entries"));
      return {
        verb: msg("Listed"),
        target: get("path") || ".",
        stat: entries != null ? t("{n} entries", { n: entries }) : undefined,
        standalone: false,
      };
    }
    case "search": {
      const matches = asNumber(field(meta, "matches"));
      const files = asNumber(field(meta, "files"));
      const grep = call.name === GREP;
      return {
        verb: grep ? msg("Searched") : msg("Found"),
        target: grep ? `"${get("pattern")}"` : get("pattern"),
        stat: matches != null ? searchStat(matches, grep ? files : undefined) : undefined,
        standalone: false,
      };
    }
    case "edit":
    case "write": {
      const created = field(meta, "created") === true;
      const edited = call.kind === "write" ? msg("Wrote") : msg("Edited");
      const added = asNumber(field(meta, "added"));
      const removed = asNumber(field(meta, "removed"));
      const stat = added != null ? `+${added}${removed ? ` −${removed}` : ""}` : undefined;
      return {
        verb: created ? msg("Created") : edited,
        target: get("path"),
        stat,
        statTone: "ok",
        standalone: true,
      };
    }
    case "bash":
      return describeBash(call);
    case "command":
      return {
        verb: call.name === STOP_COMMAND ? msg("Stopped") : msg("Read the output of"),
        target: get("command"),
        ...exitStat(call),
        standalone: false,
      };
    case "tasks": {
      const tasks = readTasks(meta) ?? [];
      return {
        verb: msg("Updated the tasks"),
        target: "",
        stat: t("{done} of {count} done", { done: countDone(tasks), count: tasks.length }),
        standalone: false,
      };
    }
    case "plan":
      return { verb: msg("Planned"), target: get("plan").split("\n")[0] ?? "", standalone: false };
    case "agent": {
      const tokens = asNumber(field(meta, "tokens"));
      return {
        verb: msg("Subagent"),
        target: get("title"),
        stat: tokens != null ? t("{tokens} tokens", { tokens: formatTokens(tokens) }) : undefined,
        standalone: true,
      };
    }
    case "skill":
      return {
        verb: msg("Read skill"),
        target: [get("name"), get("file")].filter(Boolean).join(" · "),
        standalone: false,
      };
    default: {
      const parts = call.name.split("__");
      const tool = parts.length >= 3 ? `${parts[1]} · ${parts.slice(2).join("__")}` : call.name;
      return { verb: msg("Called"), target: tool, standalone: false };
    }
  }
}

/** One in the background goes on after the call: it has an exit code only if it ended at once. */
function describeBash(call: ToolCall): Described {
  const inBackground = field(call.input, "background") === true;
  return {
    verb: inBackground ? msg("Started") : msg("Ran"),
    target: asString(field(call.meta, "command")) ?? asString(field(call.input, "command")) ?? "",
    ...exitStat(call),
    standalone: true,
  };
}

function exitStat({ meta }: ToolCall): Pick<Described, "stat" | "statTone"> {
  if (field(meta, "timed_out") === true) return { stat: t("timed out"), statTone: "bad" };
  const code = asNumber(field(meta, "exit_code"));
  if (code == null) return {};
  return { stat: t("exit {code}", { code }), statTone: code === 0 ? "ok" : "bad" };
}

/** "3 in 2 files" for what a search found inside files; "2 files" when it looked for files. */
function searchStat(matches: number, files: number | undefined): string {
  if (files === undefined) return matches === 1 ? t("1 file") : t("{matches} files", { matches });
  return files === 1
    ? t("{matches} in 1 file", { matches })
    : t("{matches} in {files} files", { matches, files });
}

export function StatusStat({ call, described }: { call: ToolCall; described: Described }) {
  if (isInProgress(call))
    return <LoaderCircle size={ICON.xs} className="animate-spin shrink-0" aria-label={t("Running")} />;
  if (call.status === "awaiting_permission")
    return <span className="shrink-0 text-xs text-status-permission">{t("needs permission")}</span>;
  if (call.status === "denied")
    return <span className="shrink-0 text-xs text-status-stopped">{t("denied")}</span>;
  if (call.status === "error")
    return <span className="shrink-0 text-xs text-status-stopped">{t("failed")}</span>;
  if (!described.stat) return null;
  if ((call.kind === "edit" || call.kind === "write") && described.stat.startsWith("+"))
    return <DiffStat stat={described.stat} />;
  const tone = described.statTone === "bad" ? "text-status-stopped" : "text-foreground-faint";
  return <span className={cn("shrink-0 font-mono text-xs", tone)}>{described.stat}</span>;
}

/** "Read src/app.ts 184 lines": what the line of a tool call says. */
function ToolSummary({ call, described }: { call: ToolCall; described: Described }) {
  return (
    <>
      <span className="shrink-0">{t(described.verb)}</span>
      <span className="min-w-0 truncate font-mono text-xs text-foreground-dim">{described.target}</span>
      <StatusStat call={call} described={described} />
    </>
  );
}

/** One small tool call as a line of text; unfolds to show the output. */
export function ToolRow({ call }: { call: ShownCall }) {
  const [open, setOpen] = useState(false);
  const described = describe(call);
  const output = call.output?.trim();
  return (
    <Disclosure
      open={open}
      onToggle={() => setOpen((wasOpen) => !wasOpen)}
      summary={<ToolSummary call={call} described={described} />}
    >
      {(output || call.images) && (
        <div className="flex flex-col gap-2">
          {output && <Output text={output} error={call.status === "error"} />}
          {call.images && <SentAttachments sessionId={call.sessionId} attachments={call.images} />}
        </div>
      )}
    </Disclosure>
  );
}

/** "Read 4 files, 3 searches, 1 folder" for a run of small calls. */
export function summarize(calls: ToolCall[]): string {
  const count = (kind: ToolKind) => calls.filter((call) => call.kind === kind).length;
  const reads = count("read");
  const searches = count("search");
  const lists = count("list");
  const other = calls.length - reads - searches - lists;
  const parts = [
    reads && (reads === 1 ? t("read 1 file") : t("read {count} files", { count: reads })),
    searches && (searches === 1 ? t("1 search") : t("{count} searches", { count: searches })),
    lists && (lists === 1 ? t("1 folder") : t("{count} folders", { count: lists })),
    other && (other === 1 ? t("1 tool call") : t("{count} tool calls", { count: other })),
  ].filter(Boolean) as string[];
  const text = parts.join(", ");
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** The id given, once it has stayed the same for `ms`; `null` until then. */
function useSlow(id: string | null, ms = 600): string | null {
  const [slow, setSlow] = useState<string | null>(null);
  useEffect(() => {
    if (!id) return;
    const timer = setTimeout(() => setSlow(id), ms);
    return () => clearTimeout(timer);
  }, [id, ms]);
  return id && slow === id ? id : null;
}

/** A run of reads, searches and other small calls, folded into one line so exploring the
 *  code doesn't fill the feed. While a call runs, the line shows what it is looking at. */
export function ToolGroup({ calls }: { calls: ShownCall[] }) {
  const [open, setOpen] = useState(false);
  const active = calls.find(isInProgress);
  const slow = useSlow(active?.toolUseId ?? null);
  if (calls.length === 1) return <ToolRow call={calls[0]!} />;
  const failed = calls.filter((call) => call.status === "error" || call.status === "denied").length;
  // Calls often finish in milliseconds: naming each would flicker through every file on this
  // one line. The line counts them, and names a call only once it has taken a while.
  const current = active && slow === active.toolUseId ? describe(active) : null;
  return (
    <Disclosure
      open={open}
      onToggle={() => setOpen((wasOpen) => !wasOpen)}
      summary={
        <>
          {active && <LoaderCircle size={ICON.xs} className="animate-spin shrink-0" aria-hidden />}
          <span className="shrink-0">{active ? t("Exploring") : t("Explored")}</span>
          <span className="min-w-0 truncate text-foreground-faint">
            {current ? (
              <>
                {t(current.verb)}{" "}
                <span className="font-mono text-xs text-foreground-dim">{current.target}</span>
              </>
            ) : (
              summarize(calls)
            )}
          </span>
          {failed > 0 && (
            <span className="shrink-0 text-xs text-status-stopped">
              {failed === 1 ? t("1 failed") : t("{failed} failed", { failed })}
            </span>
          )}
        </>
      }
    >
      <div className="flex max-h-90 flex-col gap-0.5 overflow-y-auto">
        <AnimatePresence initial={false}>
          {calls.map((call) => (
            <Row key={call.toolUseId}>
              <ToolRow call={call} />
            </Row>
          ))}
        </AnimatePresence>
      </div>
    </Disclosure>
  );
}

function Output({ text, error }: { text: string; error?: boolean }) {
  return (
    <pre
      className={cn(
        "m-0 max-h-72 overflow-auto rounded-md bg-muted px-3 py-2 font-mono text-xs leading-5 whitespace-pre-wrap",
        error ? "text-danger" : "text-foreground-subtle",
      )}
    >
      {text.length > 20_000 ? `${text.slice(0, 20_000)}\n…` : text}
    </pre>
  );
}

/** An edit (unfolds to its diff) or a command (unfolds to its output), on a line of its own.
 *  A failed command starts unfolded. */
export function ToolCard({ call }: { call: ToolCall }) {
  const described = describe(call);
  const hunks = toHunks(field(call.meta, "hunks"));
  const failed = call.status === "error" || described.statTone === "bad";
  const [open, setOpen] = useState(call.kind === "bash" && failed);
  const output = call.output?.trim();
  return (
    <Disclosure
      open={open}
      onToggle={() => setOpen((wasOpen) => !wasOpen)}
      summary={<ToolSummary call={call} described={described} />}
    >
      {hunks.length > 0 ? (
        <div className="overflow-hidden rounded-md border border-border">
          <DiffView hunks={hunks} maxLines={40} />
        </div>
      ) : (
        output && <Output text={output} error={failed} />
      )}
    </Disclosure>
  );
}

function DiffStat({ stat }: { stat: string }) {
  const [added, removed] = stat.split(" ");
  return (
    <span className="flex shrink-0 gap-1.5 font-mono text-xs">
      <span className="text-success">{added}</span>
      {removed && <span className="text-status-stopped">{removed}</span>}
    </span>
  );
}
