import { openUrl } from "@tauri-apps/plugin-opener";
import { ArrowDown, ArrowUp, GitBranch, GitPullRequest, RefreshCw } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { Button } from "@/components/ui/button";
import { isActive } from "@/features/sessions/status";
import type { PullRequest, RepoStatus, Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { AnimatePresence, fade, motion } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { BranchSwitcher } from "./BranchSwitcher";
import { SourceControlMenu } from "./SourceControlMenu";
import { usePullRequest } from "./useGit";
import type { SourceControl } from "./useSourceControl";

/** The branch with how far it is from its remote and its pull request, syncing and the menu. */
export function ChangesHeader({
  git,
  scope,
  status,
  session,
}: {
  git: SourceControl;
  scope: Scope;
  status: RepoStatus | null | undefined;
  session?: Session;
}) {
  const pullRequest = usePullRequest(scope).data;
  /** An agent's worktree stays on its branch; without one, this is the project folder. */
  const canSwitch = !session?.worktreePath;
  const working = !!session && isActive(session);

  return (
    <>
      {status?.branch && (
        <div className="flex min-w-0 items-center gap-1.5 px-1 text-xs text-muted-foreground">
          {canSwitch ? (
            <BranchSwitcher
              projectId={scope.projectId}
              branch={status.branch}
              disabled={git.busy || working}
              onSwitch={(branch, options) => void git.switchBranch(branch, options)}
            />
          ) : (
            <>
              <GitBranch size={ICON.xs} className="shrink-0" />
              <span className="truncate font-mono" title={status.branch}>
                {status.branch}
              </span>
            </>
          )}
          <AnimatePresence initial={false}>
            {status.ahead > 0 && (
              <CommitCount key="ahead" title={t("Commits to push")} icon={<ArrowUp size={ICON.xs} />}>
                {status.ahead}
              </CommitCount>
            )}
            {status.behind > 0 && (
              <CommitCount key="behind" title={t("Commits to pull")} icon={<ArrowDown size={ICON.xs} />}>
                {status.behind}
              </CommitCount>
            )}
          </AnimatePresence>
          {pullRequest && <PullRequestLink pullRequest={pullRequest} />}
        </div>
      )}
      {status && !status.branch && (
        <span className="truncate px-1 text-xs text-muted-foreground">{t("No branch")}</span>
      )}
      <span className="flex-1" />
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Sync")}
        title={t("Sync (pull, then push)")}
        disabled={git.busy}
        onClick={() => void git.remote("sync")}
      >
        <RefreshCw size={ICON.sm} className={cn(git.syncing && "animate-spin")} />
      </Button>
      <SourceControlMenu
        git={git}
        scope={scope}
        status={status}
        pullRequest={pullRequest}
        canOpenPullRequest={!!session?.branch}
        canSwitch={canSwitch && !working}
      />
    </>
  );
}

function CommitCount({ title, icon, children }: { title: string; icon: ReactNode; children: number }) {
  return (
    <motion.span {...fade} title={title} className="flex items-center">
      {icon}
      {children}
    </motion.span>
  );
}

function PullRequestLink({ pullRequest }: { pullRequest: PullRequest }) {
  return (
    <Button
      variant="link"
      size="xs"
      onClick={() => void openUrl(pullRequest.url)}
      className="gap-1 text-info hover:text-info hover:underline"
    >
      <GitPullRequest size={ICON.xs} />#{pullRequest.number} {pullRequest.state.toLowerCase()}
    </Button>
  );
}
