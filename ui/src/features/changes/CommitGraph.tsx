import { ChevronRight } from "lucide-react";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { Badge } from "@/components/ui/badge";
import { relativeTime } from "@/features/agent/format";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { useGraph } from "./useGit";

/** The last commits, newest first, under the changes. */
export function CommitGraph({
  scope,
  open,
  onToggle,
  branch,
}: {
  scope: Scope;
  open: boolean;
  onToggle: () => void;
  branch?: string | null;
}) {
  const graph = useGraph(scope, open);
  const commits = graph.data ?? [];
  return (
    <div className="flex min-h-0 flex-1 flex-col border-t border-border">
      <button
        type="button"
        aria-expanded={open}
        onClick={onToggle}
        className="flex h-8 shrink-0 items-center gap-1.5 px-0.5 text-left text-2xs font-semibold tracking-wider text-foreground-subtle uppercase"
      >
        <ChevronRight size={ICON.xs} className={cn("transition-transform", open && "rotate-90")} />
        {t("Graph")}
        {commits.length > 0 && (
          <span className="font-normal tracking-normal text-muted-foreground normal-case">
            {commits.length}
          </span>
        )}
      </button>
      <Collapse open={open} className="flex min-h-0 flex-col">
        <div role="list" aria-label={t("Commit graph")} className="min-h-0 overflow-y-auto pb-1">
          {commits.length === 0 && graph.isSuccess && (
            <p className="m-1.5 text-sm text-muted-foreground">{t("No commits yet.")}</p>
          )}
          {commits.map((commit, index) => (
            <div
              key={commit.id}
              role="listitem"
              title={`${commit.shortId} · ${commit.author}\n${commit.summary}`}
              className="flex h-7 items-center gap-2 px-1"
            >
              <CommitDot first={index === 0} last={index === commits.length - 1} />
              <span className="flex min-w-0 flex-1 items-center gap-1.5">
                <span className="min-w-20 flex-1 truncate text-sm text-foreground-dim">{commit.summary}</span>
                <CommitRefs refs={commit.refs} branch={branch} />
              </span>
              <span className="shrink-0 text-2xs text-foreground-faint">{relativeTime(commit.time)}</span>
            </div>
          ))}
        </div>
      </Collapse>
    </div>
  );
}

/** A commit on the line that joins it to the ones above and below. */
function CommitDot({ first, last }: { first: boolean; last: boolean }) {
  return (
    <span className="relative flex h-7 w-3 shrink-0 justify-center">
      {!last && <span className="absolute top-3.5 bottom-0 w-px bg-border-strong" />}
      {!first && <span className="absolute top-0 h-3.5 w-px bg-border-strong" />}
      <span
        className={cn(
          "relative mt-2.5 size-2 rounded-full",
          first ? "bg-primary" : "border border-muted-foreground bg-card",
        )}
      />
    </span>
  );
}

/** Refs shown on a commit line; the rest fold into a "+N" badge. */
const MAX_REFS = 2;

/** The branches and tags on a commit: the checked-out one first, at most `MAX_REFS`, each
 *  cut with an ellipsis when long. The full names are in the tooltips. */
function CommitRefs({ refs, branch }: { refs: string[]; branch?: string | null }) {
  const isCurrent = (ref: string) => ref === branch || ref.startsWith("HEAD");
  const ordered = [...refs.filter(isCurrent), ...refs.filter((ref) => !isCurrent(ref))];
  const shown = ordered.slice(0, MAX_REFS);
  const rest = ordered.slice(MAX_REFS);
  if (ordered.length === 0) return null;
  return (
    <span className="flex max-w-1/2 min-w-0 shrink items-center gap-1">
      {shown.map((ref) => (
        <Badge
          key={ref}
          title={ref}
          className={cn(
            "max-w-28 min-w-10 shrink justify-start px-1",
            isCurrent(ref) && "shrink-0 border-transparent bg-accent text-foreground",
          )}
        >
          <span className="truncate">{ref.replace(/^HEAD -> /, "")}</span>
        </Badge>
      ))}
      {rest.length > 0 && (
        <Badge title={rest.join("\n")} className="px-1">
          +{rest.length}
        </Badge>
      )}
    </span>
  );
}
