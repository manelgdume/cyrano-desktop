import { useQuery } from "@tanstack/react-query";
import { useLayoutEffect, useRef } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { shortPath } from "@/features/agent/format";
import { commands, type GitRecord } from "@/ipc/api";
import { AnimatePresence, Row } from "@/lib/motion";
import { cn } from "@/lib/utils";

/** The commands git ran for the user or an agent, and what it said, newest at the bottom. */
export function GitOutputPanel() {
  const output = useQuery({
    queryKey: keys.gitOutput,
    queryFn: () => commands.listGitOutputCommand().then((response) => response.records),
    refetchInterval: 2_000,
    staleTime: 0,
  });
  const box = useRef<HTMLElement>(null);
  /** At the end, and so following what comes in; scrolling up stops it. */
  const following = useRef(true);
  const records = output.data ?? [];
  const last = records.at(-1)?.time;
  useLayoutEffect(() => {
    if (following.current && box.current) box.current.scrollTop = box.current.scrollHeight;
  }, [last]);

  return (
    <section
      ref={box}
      aria-label={t("Git output")}
      onScroll={(event) => {
        const { scrollTop, scrollHeight, clientHeight } = event.currentTarget;
        following.current = scrollHeight - scrollTop - clientHeight < 24;
      }}
      className="h-full min-h-0 overflow-y-auto rounded-lg border border-border bg-secondary p-2.5"
    >
      {output.isSuccess && records.length === 0 && (
        <p className="m-0 text-sm text-foreground-subtle">
          {t("Nothing yet. The git commands that change something or reach a remote show up here.")}
        </p>
      )}
      <AnimatePresence initial={false}>
        {records.map((record) => (
          <Row key={`${record.time}-${record.command}`}>
            <Entry record={record} />
          </Row>
        ))}
      </AnimatePresence>
    </section>
  );
}

function Entry({ record }: { record: GitRecord }) {
  return (
    <div className="flex flex-col gap-0.5 pb-2.5 font-mono text-xs leading-5 ligatures-none">
      <div className="flex gap-2 text-2xs text-foreground-faint">
        <span>{new Date(record.time).toLocaleTimeString()}</span>
        <span className="min-w-0 truncate" title={record.dir}>
          {shortPath(record.dir).name}
        </span>
        <span className="ml-auto shrink-0">{record.durationMs} ms</span>
      </div>
      <div className={cn("break-words", record.ok ? "text-foreground" : "text-status-stopped")}>
        {record.command}
      </div>
      {record.output && (
        <div className="break-words whitespace-pre-wrap text-muted-foreground">{record.output}</div>
      )}
    </div>
  );
}
