import { useState, type ReactNode } from "react";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { Button } from "@/components/ui/button";
import { errorMessage, type Session } from "@/ipc/api";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { ChangeGroups } from "./ChangeGroups";
import { ChangesHeader } from "./ChangesHeader";
import { CommitBox } from "./CommitBox";
import { CommitGraph } from "./CommitGraph";
import { OperationBanner } from "./OperationBanner";
import { useChanges } from "./useGit";
import { useSourceControl, type SourceControl } from "./useSourceControl";

/** The Changes tab of the right panel: stage, commit, sync and PR, with the Graph below. */
export function ChangesPanel({ scope, session }: { scope: Scope; session?: Session }) {
  const [graphOpen, setGraphOpen] = useState(true);
  const changes = useChanges(scope);
  const status = changes.data;
  const git = useSourceControl(scope, status, session);

  if (changes.isSuccess && status === null) {
    return (
      <PanelFrame>
        <NoRepository git={git} />
      </PanelFrame>
    );
  }

  return (
    <PanelFrame
      header={<ChangesHeader git={git} scope={scope} status={status} session={session} />}
      footer={
        <div className="flex max-h-2/5 shrink-0 flex-col">
          <CommitGraph
            scope={scope}
            open={graphOpen}
            onToggle={() => setGraphOpen((open) => !open)}
            branch={status?.branch}
          />
        </div>
      }
    >
      {/* No gap here: the blocks below grow and shrink, and a gap would stay at full size while
            one shrinks to nothing, then vanish at once when it goes. Each spaces itself instead,
            inside the part that animates. */}
      <div className="flex flex-col">
        <OperationBanner git={git} operation={status?.operation} />
        <CommitBox git={git} status={status} />
        <ActionReport error={git.error} notice={git.notice} />
        <ChangeGroups git={git} changes={status?.changes} loaded={changes.isSuccess} />
      </div>
    </PanelFrame>
  );
}

function PanelFrame({
  header,
  footer,
  children,
}: {
  header?: ReactNode;
  footer?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section aria-label={t("Source control")} className="flex h-full min-h-0 flex-col">
      <div className="flex h-9 shrink-0 items-center gap-1">{header}</div>
      <div className="min-h-0 flex-1 overflow-y-auto pb-4">{children}</div>
      {footer}
    </section>
  );
}

function NoRepository({ git }: { git: SourceControl }) {
  return (
    <>
      <div className="flex flex-col items-start gap-2 p-2.5">
        <p className="m-0 text-sm text-foreground-subtle">
          {t("This folder is not a git repository, so there are no changes to review.")}
        </p>
        <Button
          variant="outline"
          size="xs"
          disabled={git.busy}
          onClick={() => void git.clone()}
          className="border-input"
        >
          {t("Clone a repository…")}
        </Button>
      </div>
      <ActionReport error={git.error} notice={git.notice} />
    </>
  );
}

/** What the last action said, or why it failed. */
function ActionReport({ error, notice }: { error: unknown; notice: string | null }) {
  const text = error ? errorMessage(error) : notice;
  return (
    <Collapse open={!!text}>
      <div className="pt-3">
        <p
          role={error ? "alert" : "status"}
          title={text ?? undefined}
          className={cn(
            "m-0 line-clamp-4 px-1 text-xs break-words whitespace-pre-wrap",
            error ? "text-status-stopped" : "text-muted-foreground",
          )}
        >
          {text}
        </p>
      </div>
    </Collapse>
  );
}
