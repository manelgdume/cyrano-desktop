/** The path with `/` between its folders, whatever the system. */
export const toSlashes = (path: string) => path.replaceAll("\\", "/");

/** What goes between the folders of `path`, in the way it is written. */
export const separatorOf = (path: string) => (path.includes("\\") ? "\\" : "/");

/** The full path of `path`, given inside `folder` with `/`, written the way `folder` is. */
export function joinPath(folder: string, path: string): string {
  const separator = separatorOf(folder);
  return `${folder.replace(/[\\/]+$/, "")}${separator}${path.replaceAll("/", separator)}`;
}
