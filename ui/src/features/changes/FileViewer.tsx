import { useQuery } from "@tanstack/react-query";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { Code2, FolderOpen, X } from "lucide-react";
import { t } from "@/app/i18n";
import { keys, type Scope } from "@/app/queries/keys";
import { DiffView, toHunks } from "@/components/diff-view";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { commands, errorMessage, type FileView } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { isSaveKey } from "@/lib/keyboard";
import { Swap } from "@/lib/motion";
import { joinPath, toSlashes } from "@/lib/paths";
import { useUi, type FileMode } from "@/stores/ui";
import { useAutosave, type Autosave } from "./useAutosave";
import { useFileView, useGitActions } from "./useGit";

/** Center view for one file: its diff (opened from Changes) or an editor that saves as you
 *  type (opened from Files). */
export function FileViewer({
  scope,
  path,
  mode,
  branch,
}: {
  scope: Scope;
  path: string;
  mode: FileMode;
  branch?: string | null;
}) {
  const { data: file, isLoading, error } = useFileView(scope, path);
  const git = useGitActions(scope);
  const content = file?.worktree ?? null;
  const isText = !!file && !file.binary;
  const editable = mode === "edit" && isText && content !== null;
  const isDeleted = mode === "edit" && isText && content === null;
  const editor = useAutosave({
    path,
    content,
    enabled: editable,
    save: (savedPath, text) => git.save.mutateAsync({ path: savedPath, content: text }),
  });

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <FileHeader scope={scope} path={path} />
      <Swap id={mode} className="min-h-0 flex-1 overflow-auto bg-card">
        {isLoading && <p className="m-4 text-muted-foreground">{t("Loading…")}</p>}
        <ErrorMessage error={error} className="m-4" />
        {file?.binary && <Note>{t("Binary file: no preview.")}</Note>}
        {isText && mode === "diff" && <FileDiff file={file} />}
        {isDeleted && <Note>{t("The file was deleted in the working tree.")}</Note>}
        {editable && <FileEditor path={path} editor={editor} />}
      </Swap>
      <div className="flex h-8.5 shrink-0 items-center justify-between gap-3 border-t border-border px-5 text-xs text-muted-foreground">
        <span role="status">{editable ? describeSaving(editor) : file && countLines(file)}</span>
        <span className="font-mono">{branch}</span>
      </div>
    </div>
  );
}

function FileHeader({ scope, path }: { scope: Scope; path: string }) {
  const closeFile = useUi((ui) => ui.closeFile);
  const workdir = useQuery({
    queryKey: keys.workdir(scope),
    queryFn: () => commands.getWorkdirCommand(scope).then((response) => response.dir),
    staleTime: Infinity,
  });
  const fullPath = workdir.data ? joinPath(workdir.data, path) : null;
  return (
    <div className="flex h-11 shrink-0 items-center gap-2 border-b border-border px-4">
      <span className="min-w-0 flex-1 truncate font-mono text-xs text-foreground-dim" title={path}>
        {path}
      </span>
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Open in editor")}
        title={t("Open in VS Code")}
        disabled={!fullPath}
        onClick={() => fullPath && void openUrl(`vscode://file/${toSlashes(fullPath)}`)}
      >
        <Code2 size={ICON.sm} />
      </Button>
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Reveal in folder")}
        disabled={!fullPath}
        onClick={() => fullPath && void revealItemInDir(fullPath)}
      >
        <FolderOpen size={ICON.sm} />
      </Button>
      <Button variant="ghost" size="icon" aria-label={t("Close file")} onClick={closeFile}>
        <X size={ICON.sm} />
      </Button>
    </div>
  );
}

function Note({ children }: { children: string }) {
  return <p className="m-4 text-foreground-subtle">{children}</p>;
}

function FileDiff({ file }: { file: FileView }) {
  const hunks = [...toHunks(file.staged.hunks), ...toHunks(file.unstaged.hunks)];
  if (hunks.length === 0) return <Note>{t("No changes in this file.")}</Note>;
  return <DiffView hunks={hunks} numbers />;
}

function FileEditor({ path, editor }: { path: string; editor: Autosave }) {
  if (editor.draft === null) return null;
  return (
    <Textarea
      variant="ghost"
      aria-label={t("Edit {path}", { path })}
      autoFocus
      spellCheck={false}
      wrap="off"
      value={editor.draft}
      onChange={(event) => editor.change(event.target.value)}
      onBlur={editor.flush}
      onKeyDown={(event) => {
        if (isSaveKey(event)) {
          event.preventDefault();
          editor.flush();
        }
      }}
      className="h-full px-5 py-3 font-mono leading-5.25 ligatures-none tab-4"
    />
  );
}

function describeSaving({ error, saving, dirty, savedOnce }: Autosave): string {
  if (error) return t("Not saved: {error}", { error: errorMessage(error) });
  if (saving) return t("Saving…");
  if (dirty) return t("Editing…");
  return savedOnce ? t("Saved") : t("Changes save automatically");
}

/** Lines added and removed, staged or not: `+3 −1`. */
function countLines({ staged, unstaged }: FileView): string {
  const added = (staged.added ?? 0) + (unstaged.added ?? 0);
  const removed = (staged.removed ?? 0) + (unstaged.removed ?? 0);
  return `+${added} −${removed}`;
}
