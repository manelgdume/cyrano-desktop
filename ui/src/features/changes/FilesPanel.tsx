import { ChevronRight, File, Folder, Search } from "lucide-react";
import { useMemo, useState, type ReactNode } from "react";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { Input } from "@/components/ui/input";
import { shortPath } from "@/features/agent/format";
import { toggled } from "@/lib/collections";
import { ICON } from "@/lib/icons";
import { AnimatePresence, Row } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { useUi } from "@/stores/ui";
import { KIND_COLOR } from "./changeRows";
import { buildTree, visibleRows, type TreeNode } from "./fileTree";
import { useChanges, useFiles } from "./useGit";

/** Files shown for a filter: more would be slow to draw, and no help. */
const MAX_MATCHES = 300;

/** The Files tab of the right panel: the repository tree; a file opens in the editor. */
export function FilesPanel({ scope }: { scope: Scope }) {
  const files = useFiles(scope);
  const [filter, setFilter] = useState("");
  // Kept here and not in the tree, which goes while the filter is in use.
  const [openFolders, setOpenFolders] = useState<ReadonlySet<string>>(new Set());
  const query = filter.trim().toLowerCase();

  return (
    <section aria-label={t("Files")} className="flex h-full min-h-0 flex-col overflow-y-auto pt-1 pb-4">
      <div className="flex flex-col gap-2">
        <FileFilter value={filter} onChange={setFilter} />
        {files.isLoading && <p className="m-1.5 text-sm text-muted-foreground">{t("Loading files…")}</p>}
        {query ? (
          <FoundFiles files={files.data} query={query} />
        ) : (
          <FileTree
            scope={scope}
            files={files.data}
            openFolders={openFolders}
            onToggle={(path) => setOpenFolders((open) => toggled(open, path))}
          />
        )}
      </div>
    </section>
  );
}

function FileFilter({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <label className="flex h-8 items-center gap-2 rounded-md border border-border bg-muted px-2.5 text-muted-foreground">
      <Search size={ICON.sm} />
      <Input
        variant="ghost"
        aria-label={t("Filter files")}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={t("Filter files")}
      />
    </label>
  );
}

function FoundFiles({ files = [], query }: { files?: string[]; query: string }) {
  const { selected, openInEditor } = useEditor();
  const matches = files.filter((path) => path.toLowerCase().includes(query)).slice(0, MAX_MATCHES);
  return (
    <>
      <FileList>
        {matches.map((path) => {
          const { name, dir } = shortPath(path);
          return (
            <button
              key={path}
              type="button"
              role="treeitem"
              aria-selected={selected === path}
              onClick={() => openInEditor(path)}
              className="flex h-7 items-center gap-1.5 rounded-sm px-2 text-left text-sm text-foreground-dim hover:bg-hover"
            >
              <File size={ICON.sm} className="shrink-0 text-muted-foreground" />
              <span className="shrink-0 text-foreground">{name}</span>
              <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">{dir}</span>
            </button>
          );
        })}
      </FileList>
      {matches.length === 0 && <p className="m-1.5 text-sm text-muted-foreground">{t("No files match.")}</p>}
    </>
  );
}

function FileTree({
  scope,
  files,
  openFolders,
  onToggle,
}: {
  scope: Scope;
  files?: string[];
  openFolders: ReadonlySet<string>;
  onToggle: (path: string) => void;
}) {
  const { selected, openInEditor } = useEditor();
  const changes = useChanges(scope).data?.changes;
  const changeByPath = useMemo(() => new Map(changes?.map((change) => [change.path, change])), [changes]);
  const tree = useMemo(() => buildTree(files ?? []), [files]);
  const isOpen = (path: string) => openFolders.has(path);
  return (
    <FileList>
      <AnimatePresence initial={false}>
        {visibleRows(tree, isOpen).map(({ node, depth }) => (
          <Row key={node.path} className="flex flex-col">
            <TreeItem
              node={node}
              depth={depth}
              expanded={isOpen(node.path)}
              selected={selected === node.path}
              changeKind={changeByPath.get(node.path)?.kind}
              onClick={() => (node.children ? onToggle(node.path) : openInEditor(node.path))}
            />
          </Row>
        ))}
      </AnimatePresence>
    </FileList>
  );
}

/** A folder or a file of the tree; `changeKind` is the git letter of a file with changes. */
function TreeItem({
  node,
  depth,
  expanded,
  selected,
  changeKind,
  onClick,
}: {
  node: TreeNode;
  depth: number;
  expanded: boolean;
  selected: boolean;
  changeKind?: string;
  onClick: () => void;
}) {
  const isFolder = !!node.children;
  const Icon = isFolder ? Folder : File;
  return (
    <button
      type="button"
      role="treeitem"
      aria-expanded={isFolder ? expanded : undefined}
      aria-selected={selected}
      onClick={onClick}
      style={{ paddingLeft: `calc(var(--spacing) * ${2 + depth * 3.5})` }}
      className={cn(
        "flex h-7 items-center gap-1.5 rounded-sm pr-2 text-left text-sm",
        selected ? "bg-active text-foreground" : "text-foreground-dim hover:bg-hover",
      )}
    >
      {isFolder ? (
        <ChevronRight
          size={ICON.xs}
          className={cn("shrink-0 text-muted-foreground transition-transform", expanded && "rotate-90")}
        />
      ) : (
        <span className="w-2.75" />
      )}
      <Icon size={ICON.sm} className="shrink-0 text-muted-foreground" />
      <span className="min-w-0 flex-1 truncate">{node.name}</span>
      {changeKind && (
        <span className={cn("text-2xs font-semibold", KIND_COLOR[changeKind])}>{changeKind}</span>
      )}
    </button>
  );
}

function FileList({ children }: { children: ReactNode }) {
  return (
    <div role="tree" aria-label={t("Repository files")} className="flex flex-col gap-px">
      {children}
    </div>
  );
}

/** The file open in the center view, and how to open another there. */
function useEditor() {
  const selected = useUi((ui) => ui.file?.path);
  const openFile = useUi((ui) => ui.openFile);
  return { selected, openInEditor: (path: string) => openFile(path, "edit") };
}
