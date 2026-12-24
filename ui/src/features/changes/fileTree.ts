/** A file of the repository, or a folder with what is in it. */
export interface TreeNode {
  name: string;
  path: string;
  /** Only folders have them. */
  children?: Map<string, TreeNode>;
}

const newFolder = (name: string, path: string) => ({ name, path, children: new Map<string, TreeNode>() });

/** The folders and files that `paths` name, under one root. */
export function buildTree(paths: string[]): TreeNode {
  const root = newFolder("", "");
  for (const path of paths) {
    const folders = path.split("/");
    const name = folders.pop()!;
    let parent = root.children;
    let folderPath = "";
    for (const folder of folders) {
      folderPath = folderPath ? `${folderPath}/${folder}` : folder;
      const node = parent.get(folder) ?? newFolder(folder, folderPath);
      parent.set(folder, node);
      node.children ??= new Map();
      parent = node.children;
    }
    if (!parent.has(name)) parent.set(name, { name, path });
  }
  return root;
}

/** Folders first, each kind by name. */
const byKindAndName = (one: TreeNode, other: TreeNode) =>
  Number(!!other.children) - Number(!!one.children) || one.name.localeCompare(other.name);

/** The rows the tree shows, top to bottom: what is in a folder only when it is open. */
export function visibleRows(
  folder: TreeNode,
  isOpen: (path: string) => boolean,
  depth = 0,
): { node: TreeNode; depth: number }[] {
  const nodes = [...(folder.children?.values() ?? [])].sort(byKindAndName);
  return nodes.flatMap((node) => [
    { node, depth },
    ...(node.children && isOpen(node.path) ? visibleRows(node, isOpen, depth + 1) : []),
  ]);
}
