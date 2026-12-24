import { X } from "lucide-react";
import { t } from "@/app/i18n";
import { DiffView, toHunks } from "@/components/diff-view";
import { Button } from "@/components/ui/button";
import { Dialog, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { errorMessage, type FilePatch } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { usePromise } from "@/hooks/use-promise";
import { closePatch } from "@/stores/ask";

/** Lines shown of each file: a stash can hold generated ones. */
const MAX_LINES = 400;

/** What a stash changes, file by file. */
export function PatchModal({ title, files }: { title: string; files: Promise<FilePatch[]> }) {
  const { data, error } = usePromise(files);
  return (
    <Dialog label={title} onClose={closePatch} size="lg" offset="high">
      <DialogHeader>
        <DialogTitle className="min-w-0 flex-1 truncate">{title}</DialogTitle>
        <Button variant="ghost" size="icon" aria-label={t("Close")} onClick={closePatch}>
          <X size={ICON.sm} />
        </Button>
      </DialogHeader>
      <div className="min-h-0 overflow-y-auto">
        <Collapse open={!data}>
          <p role={error ? "alert" : "status"} className="m-0 p-4 text-sm text-muted-foreground">
            {error ? errorMessage(error) : t("Loading…")}
          </p>
        </Collapse>
        <Collapse open={!!data}>
          {data?.length === 0 && (
            <p className="m-0 p-4 text-sm text-muted-foreground">{t("It has no changes.")}</p>
          )}
          {data?.map((file) => (
            <PatchedFile key={file.path} file={file} />
          ))}
        </Collapse>
      </div>
    </Dialog>
  );
}

function PatchedFile({ file }: { file: FilePatch }) {
  const { path, diff } = file;
  return (
    <section aria-label={path} className="border-b border-input last:border-b-0">
      <h3 className="sticky top-0 m-0 flex items-center gap-3 bg-muted px-4 py-2 text-sm font-medium">
        <span className="min-w-0 flex-1 truncate font-mono text-xs" title={path}>
          {path}
        </span>
        {diff.added > 0 && <span className="text-xs text-success">+{diff.added}</span>}
        {diff.removed > 0 && <span className="text-xs text-danger">−{diff.removed}</span>}
      </h3>
      <PatchBody file={file} />
    </section>
  );
}

function PatchBody({ file: { binary, diff } }: { file: FilePatch }) {
  if (binary) return <Note>{t("Binary file.")}</Note>;
  if (diff.hunks.length === 0) return <Note>{t("Empty file.")}</Note>;
  return <DiffView hunks={toHunks(diff.hunks)} numbers maxLines={MAX_LINES} />;
}

function Note({ children }: { children: string }) {
  return <p className="m-0 px-4 py-3 text-sm text-muted-foreground">{children}</p>;
}
