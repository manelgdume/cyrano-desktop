import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { ErrorMessage } from "@/components/error-message";
import { Textarea } from "@/components/ui/textarea";
import { FILE_TEXT, FileFrame, FileNote } from "./FileFrame";
import { useBranchFile } from "./useGit";

/** Center view for a file of a branch that is not checked out: it can only be read. */
export function BranchFileViewer({ scope, path, branch }: { scope: Scope; path: string; branch: string }) {
  const { data: file, isLoading, error } = useBranchFile(scope, branch, path);
  const text = file?.text ?? null;
  const isMissing = !!file && !file.binary && text === null;
  return (
    <FileFrame path={path} status={t("Read only")} branch={branch}>
      {isLoading && <p className="m-4 text-muted-foreground">{t("Loading…")}</p>}
      <ErrorMessage error={error} className="m-4" />
      {file?.binary && <FileNote>{t("Binary file: no preview.")}</FileNote>}
      {isMissing && <FileNote>{t("This branch does not have the file.")}</FileNote>}
      {text !== null && (
        <Textarea
          variant="ghost"
          aria-label={t("Contents of {path}", { path })}
          readOnly
          spellCheck={false}
          wrap="off"
          value={text}
          className={FILE_TEXT}
        />
      )}
    </FileFrame>
  );
}
