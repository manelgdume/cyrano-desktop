import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { useTerminals } from "@/app/queries/terminals";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { countFiles } from "@/features/changes/changeRows";
import { useChanges } from "@/features/changes/useGit";
import { useNewTerminal } from "@/features/terminal/useNewTerminal";
import type { Session } from "@/ipc/api";
import { Swap } from "@/lib/motion";
import { RIGHT_WIDTH, useUi } from "@/stores/ui";
import { OpenTabMenu } from "./OpenTabMenu";
import { PanelBody } from "./PanelBody";
import { terminalOf } from "./panelTabInfo";
import { PanelTabs } from "./PanelTabs";

/** Right side of the window, in tabs: Changes, Files and the git output (one of each) and any
 *  number of terminals. Opening one of the first three again selects the tab already there. */
export function RightPanel({ scope, gitSession }: { scope: Scope | null; gitSession?: Session }) {
  const current = useUi((ui) => (ui.panelTab && ui.panelTabs.includes(ui.panelTab) ? ui.panelTab : null));
  const width = useUi((ui) => ui.rightWidth);
  const setWidth = useUi((ui) => ui.setRightWidth);
  const terminals = useTerminals();
  const changes = useChanges(scope);
  const newTerminal = useNewTerminal();

  return (
    <section
      aria-label={t("Side panel")}
      className="relative flex h-full shrink-0 flex-col pb-2 pl-2"
      style={{ width }}
    >
      <ResizeHandle
        label={t("Resize side panel")}
        edge="left"
        width={width}
        min={RIGHT_WIDTH.min}
        max={RIGHT_WIDTH.max}
        onResize={setWidth}
        onReset={() => setWidth(RIGHT_WIDTH.initial)}
      />
      <div className="flex h-12 shrink-0 items-center gap-1">
        <PanelTabs current={current} changed={countFiles(changes.data?.changes)} />
        <OpenTabMenu newTerminal={newTerminal} />
      </div>
      <Swap id={current ?? "empty"} className="flex min-h-0 flex-1 flex-col">
        <PanelBody
          tab={current}
          scope={scope}
          gitSession={gitSession}
          terminal={terminalOf(current, terminals.data)}
          newTerminal={newTerminal}
        />
      </Swap>
    </section>
  );
}
