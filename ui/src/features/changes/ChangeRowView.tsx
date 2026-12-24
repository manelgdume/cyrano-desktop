import { ChevronRight, File, Folder } from "lucide-react";
import { memo, type ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { shortPath } from "@/features/agent/format";
import type { FileChange } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import { KIND_COLOR, type ChangeRow } from "./changeRows";

export interface ChangeAction {
  label: string;
  icon: ReactNode;
  run: () => unknown;
}

/** The actions of a file's row, or of a folder's: on its path, for all the `files` in it. */
export type RowActions = (row: {
  type: ChangeRow["type"];
  path: string;
  files: FileChange[];
}) => ChangeAction[];

/** Room at the start of a row, for the folders it is in; a file in a tree also skips the arrow
 *  the folders next to it have. */
const indent = (depth: number, { skipArrow = false } = {}) => ({
  paddingLeft: `calc(var(--spacing) * ${2.5 + depth * 3 + (skipArrow ? 4.25 : 0)})`,
});

/** One changed file. Memoized on what it shows: staging all files re-renders the panel a few
 *  times while its rows slide (git's answer, then the refresh), and redrawing every row each
 *  time made the animation stutter. Its callbacks act on `change.path`, so they need no compare. */
export const FileRow = memo(
  function FileRow({
    change,
    current,
    depth,
    inTree,
    onOpen,
    actions,
  }: {
    change: FileChange;
    current: boolean;
    depth: number;
    /** Its folder is a row above, so it isn't repeated here. */
    inTree: boolean;
    onOpen: (path: string) => void;
    actions: RowActions;
  }) {
    const { name, dir } = shortPath(change.path);
    return (
      <div
        className={cn(
          "group/row flex h-7 items-center rounded-sm pr-1",
          current ? "bg-active" : "hover:bg-hover",
        )}
      >
        <button
          type="button"
          aria-current={current || undefined}
          onClick={() => onOpen(change.path)}
          title={change.path}
          style={indent(depth, { skipArrow: inTree })}
          className="flex h-7 min-w-0 flex-1 items-center gap-1.75 pr-1 text-left text-sm text-foreground-dim"
        >
          <File size={ICON.sm} className="shrink-0 text-muted-foreground" />
          <span className={cn("text-foreground", inTree ? "min-w-0 flex-1 truncate" : "shrink-0")}>
            {name}
          </span>
          {!inTree && <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">{dir}</span>}
        </button>
        <RowButtons actions={actions({ type: "file", path: change.path, files: [change] })} />
        <span
          className={cn(
            "w-4 text-center text-2xs font-semibold",
            KIND_COLOR[change.kind] ?? "text-muted-foreground",
          )}
        >
          {change.kind}
        </span>
      </div>
    );
  },
  (before, after) =>
    before.current === after.current &&
    before.depth === after.depth &&
    before.inTree === after.inTree &&
    before.change.path === after.change.path &&
    before.change.kind === after.change.kind &&
    before.change.staged === after.change.staged,
);

/** A folder of the tree of changes. */
export function FolderRow({
  row,
  open,
  onToggle,
  actions,
}: {
  row: Extract<ChangeRow, { type: "folder" }>;
  open: boolean;
  onToggle: () => void;
  actions: ChangeAction[];
}) {
  return (
    <div className="group/row flex h-7 items-center rounded-sm pr-1 hover:bg-hover">
      <button
        type="button"
        aria-expanded={open}
        onClick={onToggle}
        title={row.path}
        style={indent(row.depth)}
        className="flex h-7 min-w-0 flex-1 items-center gap-1.5 pr-1 text-left text-sm text-foreground-dim"
      >
        <ChevronRight
          size={ICON.xs}
          className={cn("shrink-0 text-muted-foreground transition-transform", open && "rotate-90")}
        />
        <Folder size={ICON.sm} className="shrink-0 text-muted-foreground" />
        <span className="min-w-0 flex-1 truncate">{row.name}</span>
      </button>
      <RowButtons actions={actions} />
      <span className="w-4 text-center text-2xs text-muted-foreground">{row.files.length}</span>
    </div>
  );
}

/** A row's actions, there when it is pointed at. */
function RowButtons({ actions }: { actions: ChangeAction[] }) {
  return (
    <span className="flex gap-px opacity-0 group-hover/row:opacity-100 focus-within:opacity-100">
      {actions.map((action) => (
        <ActionButton key={action.label} action={action} />
      ))}
    </span>
  );
}

export function ActionButton({ action }: { action: ChangeAction }) {
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={action.label}
      onClick={() => void action.run()}
      className="rounded-sm text-foreground-subtle"
    >
      {action.icon}
    </Button>
  );
}
