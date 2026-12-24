import { PanelLeft, Search } from "lucide-react";
import { useSessions } from "@/app/queries/sessions";
import { Logo } from "@/components/logo";
import { Button } from "@/components/ui/button";
import { Kbd } from "@/components/ui/kbd";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";
import { Swap } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { WindowControls, inTauri, isMac } from "./WindowControls";
import { t } from "@/app/i18n";

/** The window's title bar: drag it to move the window, double-click it to maximize. */
export function WindowBar() {
  const toggleLeft = useUi((ui) => ui.toggleLeft);
  const leftOpen = useUi((ui) => ui.leftOpen);
  const sessions = useSessions();
  const openModal = useUi((ui) => ui.openModal);
  const running = sessions.data?.filter((session) => session.status === "running").length ?? 0;

  return (
    <header
      aria-label={t("Window")}
      data-tauri-drag-region
      className={cn(
        "relative flex h-10 shrink-0 items-center gap-1 select-none",
        inTauri && isMac ? "pl-19.5" : "pl-2",
        inTauri && !isMac ? "pr-0" : "pr-2",
      )}
    >
      {!isMac && <Logo className="pointer-events-none mx-2 size-3.5 shrink-0" />}
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Toggle sidebar")}
        title={t("Toggle sidebar (Ctrl+B)")}
        aria-pressed={leftOpen}
        onClick={toggleLeft}
      >
        <PanelLeft size={ICON.md} />
      </Button>
      <button
        type="button"
        onClick={() => openModal("search")}
        aria-label={t("Search sessions and commands")}
        title={t("Search (Ctrl+K)")}
        className="absolute top-1.5 left-1/2 flex h-7 w-command -translate-x-1/2 items-center gap-2 rounded-md border border-border bg-muted px-2.5 text-left text-sm text-foreground-faint hover:border-input hover:text-muted-foreground"
      >
        <Search size={ICON.sm} />
        <span className="flex-1 truncate">{t("Search sessions")}</span>
        <Kbd>Ctrl K</Kbd>
      </button>
      <span data-tauri-drag-region className="h-full flex-1" />
      <span data-tauri-drag-region className="mr-1.5 flex items-center gap-1.5 text-xs text-muted-foreground">
        <span
          data-tauri-drag-region
          className={cn(
            "size-1.5 rounded-full bg-status-running",
            running ? "animate-pulse-soft" : "opacity-30",
          )}
        />
        <Swap id={String(running)}>
          {running === 0 ? t("No agents running") : t("{running} running", { running })}
        </Swap>
      </span>
      <WindowControls />
    </header>
  );
}
