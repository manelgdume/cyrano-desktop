import { useQuery } from "@tanstack/react-query";
import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { Code2, FolderOpen } from "lucide-react";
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
import type { FileMode } from "@/stores/ui";
import { FILE_TEXT, FileFrame, FileNote } from "./FileFrame";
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
    <FileFrame
      path={path}
      actions={<FileLinks scope={scope} path={path} />}
      status={editable ? describeSaving(editor) : file && countLines(file)}
      branch={branch}
    >
      <Swap id={mode} className="h-full">
        {isLoading && <p className="m-4 text-muted-foreground">{t("Loading…")}</p>}
        <ErrorMessage error={error} className="m-4" />
        {file?.binary && <FileNote>{t("Binary file: no preview.")}</FileNote>}
        {isText && mode === "diff" && <FileDiff file={file} />}
        {isDeleted && <FileNote>{t("The file was deleted in the working tree.")}</FileNote>}
        {editable && <FileEditor path={path} editor={editor} />}
      </Swap>
    </FileFrame>
  );
}

/** Opens the file in the user's editor, or its folder. */
function FileLinks({ scope, path }: { scope: Scope; path: string }) {
  const workdir = useQuery({
    queryKey: keys.workdir(scope),
    queryFn: () => commands.getWorkdirCommand(scope).then((response) => response.dir),
    staleTime: Infinity,
  });
  const fullPath = workdir.data ? joinPath(workdir.data, path) : null;
  return (
    <>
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
    </>
  );
}

function FileDiff({ file }: { file: FileView }) {
  const hunks = [...toHunks(file.staged.hunks), ...toHunks(file.unstaged.hunks)];
  if (hunks.length === 0) return <FileNote>{t("No changes in this file.")}</FileNote>;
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
      className={FILE_TEXT}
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
