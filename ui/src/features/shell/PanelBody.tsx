import { FolderTree, GitBranch, Terminal as TerminalIcon } from "lucide-react";
import { lazy, Suspense, type ReactNode } from "react";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { Button } from "@/components/ui/button";
import { ChangesPanel } from "@/features/changes/ChangesPanel";
import { FilesPanel } from "@/features/changes/FilesPanel";
import { GitOutputPanel } from "@/features/changes/GitOutputPanel";
import type { NewTerminal } from "@/features/terminal/useNewTerminal";
import type { Session, Terminal } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useUi, type PanelTab } from "@/stores/ui";

// xterm.js is large; load it the first time a terminal is shown.
const TerminalView = lazy(() =>
  import("@/features/terminal/TerminalView").then((module) => ({ default: module.TerminalView })),
);

/** What the selected tab of the side panel shows. */
export function PanelBody({
  tab,
  scope,
  gitSession,
  terminal,
  newTerminal,
}: {
  tab: PanelTab | null;
  scope: Scope | null;
  gitSession?: Session;
  /** The terminal of the tab, once it is loaded. */
  terminal?: Terminal;
  newTerminal: NewTerminal;
}) {
  if (!tab) return <NothingOpen newTerminal={newTerminal} />;
  if (tab === "output") return <GitOutputPanel />;
  if (tab === "changes") {
    if (!scope) return <Note>{t("Open a project to review its changes.")}</Note>;
    const place = `${scope.projectId}-${scope.sessionId}-${gitSession?.worktreePath ?? ""}`;
    return <ChangesPanel key={place} scope={scope} session={gitSession} />;
  }
  if (tab === "files") {
    if (!scope) return <Note>{t("Open a project to browse its files.")}</Note>;
    return <FilesPanel key={`${scope.projectId}-${scope.sessionId}`} scope={scope} />;
  }
  if (!terminal) return <Note>{t("Starting terminal…")}</Note>;
  return (
    <div className="h-full rounded-lg border border-border bg-secondary p-1.5">
      <Suspense fallback={<div className="h-full" />}>
        <TerminalView key={terminal.id} terminal={terminal} />
      </Suspense>
    </div>
  );
}

function Note({ children }: { children: ReactNode }) {
  return <p className="m-2.5 text-sm text-foreground-subtle">{children}</p>;
}

function NothingOpen({ newTerminal }: { newTerminal: NewTerminal }) {
  const openTab = useUi((ui) => ui.openPanelTab);
  return (
    <div className="flex flex-col items-start gap-2 px-1 pt-2">
      <p className="m-0 mb-1 text-sm text-foreground-subtle">{t("Nothing open in the side panel.")}</p>
      <OpenButton onClick={() => openTab("changes")}>
        <GitBranch size={ICON.sm} /> {t("Changes")}
      </OpenButton>
      <OpenButton onClick={() => openTab("files")}>
        <FolderTree size={ICON.sm} /> {t("Files")}
      </OpenButton>
      {newTerminal.canCreate && (
        <OpenButton onClick={() => newTerminal.create()}>
          <TerminalIcon size={ICON.sm} /> {t("New terminal")}
        </OpenButton>
      )}
    </div>
  );
}

function OpenButton({ onClick, children }: { onClick: () => void; children: ReactNode }) {
  return (
    <Button variant="outline" onClick={onClick} className="gap-2 border-input hover:text-foreground">
      {children}
    </Button>
  );
}
