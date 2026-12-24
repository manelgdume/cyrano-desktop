import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import type { RepoOperation } from "@/ipc/api";
import { Collapse } from "@/lib/motion";
import type { SourceControl } from "./useSourceControl";

/** What git calls each operation that can stop half way. */
const OPERATION: Record<RepoOperation, string> = {
  merge: "Merge",
  rebase: "Rebase",
  cherry_pick: "Cherry-pick",
  revert: "Revert",
};

/** There while a merge, rebase, cherry-pick or revert waits for its conflicts to be resolved. */
export function OperationBanner({
  git,
  operation,
}: {
  git: SourceControl;
  operation: RepoOperation | null | undefined;
}) {
  const actions = git.repository.operation;
  return (
    <Collapse open={!!operation}>
      <div className="pb-3">
        <div
          role="status"
          className="flex flex-col gap-2 rounded-md border border-warning/40 bg-warning/10 p-2.5"
        >
          <p className="m-0 text-xs text-foreground-dim">
            {t("{operation} in progress. Resolve the files marked with !, stage them and continue.", {
              operation: operation ? OPERATION[operation] : "",
            })}
          </p>
          <div className="flex gap-1.5">
            <Button size="xs" disabled={git.busy} onClick={() => void actions.continue()}>
              {t("Continue")}
            </Button>
            <Button
              variant="outline"
              size="xs"
              disabled={git.busy}
              onClick={() => void actions.abort()}
              className="border-input"
            >
              {t("Abort")}
            </Button>
          </div>
        </div>
      </div>
    </Collapse>
  );
}
