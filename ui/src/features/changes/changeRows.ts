import type { FileChange } from "@/ipc/api";
import { shortPath } from "@/features/agent/format";
import type { ChangesSort } from "@/stores/ui";

/** A row of the list of changes: a file, or in a tree also the folder it is in. */
export type ChangeRow =
  | { type: "file"; change: FileChange; depth: number }
  | { type: "folder"; path: string; name: string; depth: number; files: FileChange[] };

/** Text color for each git status letter. */
export const KIND_COLOR: Record<string, string> = {
  A: "text-success",
  U: "text-success",
  M: "text-warning",
  R: "text-info",
  D: "text-status-stopped",
  "!": "text-status-stopped",
};

/** Letters in the order they need attention: conflicts, then changed, new and gone files. */
const STATUS_ORDER = "!MRAUD";

export function sortChanges(changes: FileChange[], sort: ChangesSort): FileChange[] {
  const byPath = (one: FileChange, other: FileChange) => one.path.localeCompare(other.path);
  if (sort === "path") return [...changes].sort(byPath);
  if (sort === "name")
    return [...changes].sort(
      (one, other) =>
        shortPath(one.path).name.localeCompare(shortPath(other.path).name) || byPath(one, other),
    );
  return [...changes].sort(
    (one, other) => STATUS_ORDER.indexOf(one.kind) - STATUS_ORDER.indexOf(other.kind) || byPath(one, other),
  );
}

/** Files changed: one with a staged part and another that is not counts once. */
export const countFiles = (changes: FileChange[] | undefined) =>
  new Set(changes?.map((change) => change.path)).size;

interface Folder {
  folders: Map<string, Folder>;
  files: FileChange[];
}

const everyFile = (folder: Folder): FileChange[] => [
  ...[...folder.folders.values()].flatMap(everyFile),
  ...folder.files,
];

/** The changes under their folders, those first. A folder with nothing but another folder in it
 *  shares its row: `src/app`. What is inside a `closed` one is left out. */
export function treeRows(changes: FileChange[], closed: ReadonlySet<string>): ChangeRow[] {
  const root: Folder = { folders: new Map(), files: [] };
  for (const change of sortChanges(changes, "path")) {
    let folder = root;
    const { dir } = shortPath(change.path);
    for (const part of dir ? dir.split("/") : []) {
      let next = folder.folders.get(part);
      if (!next) folder.folders.set(part, (next = { folders: new Map(), files: [] }));
      folder = next;
    }
    folder.files.push(change);
  }
  const rows: ChangeRow[] = [];
  const walk = (folder: Folder, prefix: string, depth: number) => {
    for (const [first, found] of folder.folders) {
      let [name, inside] = [first, found];
      while (inside.files.length === 0 && inside.folders.size === 1) {
        const [only] = inside.folders;
        name = `${name}/${only![0]}`;
        inside = only![1];
      }
      const path = prefix + name;
      rows.push({ type: "folder", path, name, depth, files: everyFile(inside) });
      if (!closed.has(path)) walk(inside, `${path}/`, depth + 1);
    }
    for (const change of folder.files) rows.push({ type: "file", change, depth });
  };
  walk(root, "", 0);
  return rows;
}
