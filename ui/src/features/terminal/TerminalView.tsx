import { FitAddon } from "@xterm/addon-fit";
import { Terminal as Xterm } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { RotateCcw } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { upsertTerminal } from "@/app/queries/terminals";
import { commands, errorMessage, type Terminal } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useLive } from "@/stores/live";
import { clearOutput, subscribeOutput } from "@/stores/terminalOutput";
import { INITIAL_SIZE } from "./useNewTerminal";
import { Button } from "@/components/ui/button";
import { Collapse } from "@/lib/motion";
import { t } from "@/app/i18n";

/** xterm draws on a canvas, so it takes its colors and font from the theme's variables. */
function readThemeVar(name: string) {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

const TERMINAL_FONT = { size: 12.5, lineHeight: 1.25 };

const createXterm = () =>
  new Xterm({
    fontFamily: readThemeVar("--font-mono"),
    fontSize: TERMINAL_FONT.size,
    lineHeight: TERMINAL_FONT.lineHeight,
    cursorBlink: true,
    allowProposedApi: false,
    scrollback: 5000,
    theme: {
      background: readThemeVar("--color-secondary"),
      foreground: readThemeVar("--color-foreground"),
      cursor: readThemeVar("--color-primary"),
      selectionBackground: readThemeVar("--color-terminal-selection"),
    },
  });

/** A real shell (PTY) rendered with xterm.js in the side panel. Output comes from
 * `terminal_output` events. */
export function TerminalView({ terminal }: { terminal: Terminal }) {
  const host = useRef<HTMLDivElement>(null);
  const mounted = useRef<Xterm>(null);
  const exited = useLive((live) => live.exited[terminal.id]);
  const setExited = useLive((live) => live.setExited);
  const queryClient = useQueryClient();
  const [error, setError] = useState<string | null>(null);
  const isExited = exited !== undefined || !terminal.isOpen;

  useEffect(() => {
    const element = host.current;
    if (!element) return;
    const xterm = createXterm();
    const fit = new FitAddon();
    xterm.loadAddon(fit);
    xterm.open(element);
    mounted.current = xterm;
    const resize = () => {
      try {
        fit.fit();
        void commands
          .resizeTerminalCommand({ terminalId: terminal.id, cols: xterm.cols, rows: xterm.rows })
          .catch(() => {});
      } catch {
        /* not laid out yet */
      }
    };
    resize();
    const unsubscribe = subscribeOutput(terminal.id, (data) => xterm.write(data));
    // Keystrokes and xterm's own replies (cursor position reports) go to the PTY.
    const input = xterm.onData(
      (data) => void commands.writeTerminalCommand({ terminalId: terminal.id, data }).catch(() => {}),
    );
    const observer = new ResizeObserver(() => resize());
    observer.observe(element);
    xterm.focus();
    return () => {
      observer.disconnect();
      input.dispose();
      unsubscribe();
      xterm.dispose();
      mounted.current = null;
    };
  }, [terminal.id]);

  const restart = async () => {
    setError(null);
    const xterm = mounted.current;
    try {
      clearOutput(terminal.id);
      xterm?.reset();
      // Forgotten before, not after: the new shell may end before its answer gets here.
      setExited(terminal.id, undefined);
      const { terminal: reopened } = await commands.reopenTerminalCommand({
        terminalId: terminal.id,
        cols: xterm?.cols ?? INITIAL_SIZE.cols,
        rows: xterm?.rows ?? INITIAL_SIZE.rows,
      });
      upsertTerminal(queryClient, reopened);
      xterm?.focus();
    } catch (failure) {
      setError(errorMessage(failure));
    }
  };

  return (
    <div className="relative flex h-full min-h-0 flex-col">
      <div
        ref={host}
        role="application"
        aria-label={t("Terminal {title}", { title: terminal.title })}
        className="min-h-0 flex-1 overflow-hidden"
      />
      <Collapse open={isExited} className="shrink-0">
        <div className="flex items-center gap-3 border-t border-border px-2 pt-2 text-sm text-foreground-subtle">
          <span className="flex-1">
            {typeof exited === "number"
              ? t("Process exited with code {code}.", { code: exited })
              : t("Process exited.")}
          </span>
          {error && <span className="text-status-stopped">{error}</span>}
          <Button variant="outline" size="xs" onClick={() => void restart()} className="text-sm">
            <RotateCcw size={ICON.sm} />
            {t("Restart")}
          </Button>
        </div>
      </Collapse>
    </div>
  );
}
