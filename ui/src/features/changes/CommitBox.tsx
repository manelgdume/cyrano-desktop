import { ArrowDown, ArrowUp, GitCommitHorizontal, RefreshCw } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import type { RepoStatus } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { isCommitKey } from "@/lib/keyboard";
import { cn } from "@/lib/utils";
import { countFiles } from "./changeRows";
import { CommitMenu } from "./CommitMenu";
import type { SourceControl } from "./useSourceControl";

/** The commit message, and the button that commits, or syncs when all there is to do is that. */
export function CommitBox({ git, status }: { git: SourceControl; status: RepoStatus | null | undefined }) {
  const { ahead = 0, behind = 0 } = status ?? {};
  const total = countFiles(status?.changes);
  const staged = countFiles(status?.changes.filter((change) => change.staged));
  const canCommit = total > 0 && !git.busy;
  const offersSync = total === 0 && (ahead > 0 || behind > 0);

  return (
    <div className="flex flex-col gap-2">
      <Textarea
        aria-label={t("Commit message")}
        rows={2}
        value={git.message}
        onChange={(event) => git.setMessage(event.target.value)}
        onKeyDown={(event) => {
          if (!canCommit || !isCommitKey(event)) return;
          event.preventDefault();
          void git.commit();
        }}
        placeholder={total > 0 ? t("Message (Ctrl+Enter to commit)") : t("No changes to commit")}
      />
      <div className="flex gap-px">
        <Button
          disabled={offersSync ? git.busy : !canCommit}
          onClick={() => void (offersSync ? git.remote("sync") : git.commit())}
          className="min-w-0 flex-1 gap-1.75 rounded-r-none disabled:bg-accent disabled:text-foreground-faint disabled:opacity-100"
        >
          {offersSync ? (
            <SyncLabel ahead={ahead} behind={behind} syncing={git.syncing} />
          ) : (
            <CommitLabel staged={staged} />
          )}
        </Button>
        <CommitMenu git={git} dirty={total > 0} staged={staged > 0} quiet={!offersSync && !canCommit} />
      </div>
    </div>
  );
}

function CommitLabel({ staged }: { staged: number }) {
  return (
    <>
      <GitCommitHorizontal size={ICON.sm} />
      {staged > 0 ? t("Commit {size} staged", { size: staged }) : t("Commit")}
    </>
  );
}

function SyncLabel({ ahead, behind, syncing }: { ahead: number; behind: number; syncing: boolean }) {
  return (
    <>
      <RefreshCw size={ICON.sm} className={cn(syncing && "animate-spin")} />
      {t("Sync")}
      {ahead > 0 && (
        <span className="flex items-center">
          <ArrowUp size={ICON.sm} />
          {ahead}
        </span>
      )}
      {behind > 0 && (
        <span className="flex items-center">
          <ArrowDown size={ICON.sm} />
          {behind}
        </span>
      )}
    </>
  );
}
