import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { ICON } from "@/lib/icons";
import { GlyphSwap } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { t } from "@/app/i18n";

/** Running inside the Tauri webview (not in tests or a plain browser tab). */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** macOS keeps its native traffic lights over the window bar (see tauri.macos.conf.json). */
export const isMac = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);

/** Minimize, maximize/restore and close, for the undecorated window on Windows and Linux. */
export function WindowControls() {
  const maximized = useMaximized();
  if (!inTauri || isMac) return null;
  const appWindow = getCurrentWindow();

  return (
    <div className="flex h-full self-stretch">
      <ControlButton label={t("Minimize")} onClick={() => void appWindow.minimize()}>
        <Minus size={ICON.sm} strokeWidth={1.5} />
      </ControlButton>
      <ControlButton
        label={maximized ? t("Restore") : t("Maximize")}
        onClick={() => void appWindow.toggleMaximize()}
      >
        <GlyphSwap id={maximized ? "restore" : "maximize"}>
          {maximized ? (
            <Copy size={ICON.xs} strokeWidth={1.5} className="-scale-x-100" />
          ) : (
            <Square size={ICON.xs} strokeWidth={1.5} />
          )}
        </GlyphSwap>
      </ControlButton>
      <ControlButton label={t("Close")} danger onClick={() => void appWindow.close()}>
        <X size={ICON.md} strokeWidth={1.5} />
      </ControlButton>
    </div>
  );
}

function ControlButton({
  label,
  danger = false,
  onClick,
  children,
}: {
  label: string;
  danger?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={cn(
        "flex h-full w-11.5 items-center justify-center text-muted-foreground transition-colors",
        danger
          ? "hover:bg-window-close hover:text-destructive-foreground"
          : "hover:bg-accent hover:text-foreground",
      )}
    >
      {children}
    </button>
  );
}

/** Follows the window's maximized state, to swap the maximize and restore icons. */
function useMaximized() {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    if (!inTauri) return;
    const appWindow = getCurrentWindow();
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const refresh = () =>
      void appWindow.isMaximized().then((isMaximized) => !disposed && setMaximized(isMaximized));
    refresh();
    void appWindow.onResized(refresh).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);
  return maximized;
}
