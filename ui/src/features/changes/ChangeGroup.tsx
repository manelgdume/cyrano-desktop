import { useMemo, useState } from "react";
import { SectionLabel } from "@/components/section-label";
import { Badge } from "@/components/ui/badge";
import type { FileChange } from "@/ipc/api";
import { toggled } from "@/lib/collections";
import { AnimatePresence, Row } from "@/lib/motion";
import { useUi } from "@/stores/ui";
import { ActionButton, FileRow, FolderRow, type ChangeAction, type RowActions } from "./ChangeRowView";
import { sortChanges, treeRows, type ChangeRow } from "./changeRows";

/** The staged changes or the others, as a list or a tree; a file opens as a diff. */
export function ChangeGroup({
  label,
  items,
  headAction,
  rowActions,
}: {
  label: string;
  items: FileChange[];
  headAction: ChangeAction;
  rowActions: RowActions;
}) {
  const view = useUi((ui) => ui.changesView);
  const sort = useUi((ui) => ui.changesSort);
  const selected = useUi((ui) => ui.file?.path);
  const openFile = useUi((ui) => ui.openFile);
  const [closed, setClosed] = useState<ReadonlySet<string>>(new Set());
  const rows = useMemo<ChangeRow[]>(
    () =>
      view === "tree"
        ? treeRows(items, closed)
        : sortChanges(items, sort).map((change) => ({ type: "file", change, depth: 0 })),
    [items, view, sort, closed],
  );

  return (
    <div role="group" aria-label={label} className="group/sec flex flex-col">
      <div className="flex h-6.5 items-center gap-1.5 pr-1 pl-0.5">
        <SectionLabel>{label}</SectionLabel>
        <span className="flex-1" />
        <ActionButton action={headAction} />
        <Badge variant="secondary">{items.length}</Badge>
      </div>
      <AnimatePresence initial={false}>
        {rows.map((row) => (
          <Row key={row.type === "file" ? `${row.change.path}-${row.change.staged}` : `${row.path}/`}>
            <div className="pt-px">
              {row.type === "file" ? (
                <FileRow
                  change={row.change}
                  current={selected === row.change.path}
                  depth={row.depth}
                  inTree={view === "tree"}
                  onOpen={(path) => openFile(path, "diff")}
                  actions={rowActions}
                />
              ) : (
                <FolderRow
                  row={row}
                  open={!closed.has(row.path)}
                  onToggle={() => setClosed((paths) => toggled(paths, row.path))}
                  actions={rowActions(row)}
                />
              )}
            </div>
          </Row>
        ))}
      </AnimatePresence>
    </div>
  );
}
