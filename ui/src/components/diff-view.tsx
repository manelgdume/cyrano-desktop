import type { Json } from "@/ipc/api";
import { cn } from "@/lib/utils";
import { t } from "@/app/i18n";

export interface UiDiffLine {
  kind: "context" | "added" | "removed";
  oldLine: number | null;
  newLine: number | null;
  text: string;
}
export interface UiHunk {
  header: string;
  lines: UiDiffLine[];
}

/** Hunks from a DTO or from tool meta (serde default: `Added`, `old_line`). */
export function toHunks(json: Json | undefined): UiHunk[] {
  if (!Array.isArray(json)) return [];
  return json.flatMap((hunk) => {
    if (!hunk || typeof hunk !== "object" || Array.isArray(hunk)) return [];
    const lines = Array.isArray(hunk.lines) ? hunk.lines : [];
    return [
      {
        header: typeof hunk.header === "string" ? hunk.header : "",
        lines: lines.flatMap((line) => {
          if (!line || typeof line !== "object" || Array.isArray(line)) return [];
          const kind = String(line.kind ?? "context").toLowerCase();
          const numberOrNull = (value: Json | undefined) => (typeof value === "number" ? value : null);
          return [
            {
              kind: kind === "added" || kind === "removed" ? kind : "context",
              oldLine: numberOrNull(line.oldLine ?? line.old_line),
              newLine: numberOrNull(line.newLine ?? line.new_line),
              text: typeof line.text === "string" ? line.text : "",
            } satisfies UiDiffLine,
          ];
        }),
      },
    ];
  });
}

const ROW = {
  context: "text-muted-foreground",
  added: "bg-success/10 text-success",
  removed: "bg-status-stopped/10 text-danger",
} as const;
const SIGN = { context: " ", added: "+", removed: "-" } as const;

/** Unified diff. `numbers` adds old/new line gutters (file viewer); off for the feed. */
export function DiffView({
  hunks,
  numbers = false,
  maxLines,
}: {
  hunks: UiHunk[];
  numbers?: boolean;
  maxLines?: number;
}) {
  let budget = maxLines ?? Infinity;
  let hidden = 0;
  return (
    <div data-slot="diff-view" className="overflow-x-auto py-2 font-mono text-xs leading-5 ligatures-none">
      {hunks.map((hunk, hunkIndex) => (
        <div key={hunkIndex}>
          {numbers && hunk.header && <div className="px-3.5 text-foreground-faint">{hunk.header}</div>}
          {hunk.lines.map((line, lineIndex) => {
            if (budget <= 0) {
              hidden++;
              return null;
            }
            budget--;
            return (
              <div key={lineIndex} className={cn("flex whitespace-pre", ROW[line.kind])}>
                {numbers && (
                  <>
                    <span className="w-11 shrink-0 pr-2 text-right text-foreground-faint select-none">
                      {line.oldLine ?? ""}
                    </span>
                    <span className="w-11 shrink-0 pr-2 text-right text-foreground-faint select-none">
                      {line.newLine ?? ""}
                    </span>
                  </>
                )}
                <span className="pr-3.5 pl-3.5">
                  {SIGN[line.kind]} {line.text}
                </span>
              </div>
            );
          })}
        </div>
      ))}
      {hidden > 0 && (
        <div className="px-3.5 pt-1 text-foreground-faint">{t("… {hidden} more lines", { hidden })}</div>
      )}
    </div>
  );
}
