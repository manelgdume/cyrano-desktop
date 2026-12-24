import { useEffect } from "react";
import { useUi } from "@/stores/ui";
import { useNewAgent } from "@/features/sessions/useNewAgent";
import { useNewTerminal } from "@/features/terminal/useNewTerminal";

/**
 * Global shortcuts (Ctrl on Windows/Linux, ⌘ on macOS): K search, N new agent, ` new terminal
 * (Ctrl on every platform), B sidebar, J changes panel, comma settings, slash shortcuts.
 */
export function useShortcuts() {
  const newAgent = useNewAgent();
  const newTerminal = useNewTerminal();
  const ui = useUi();

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (
        event.ctrlKey &&
        !event.metaKey &&
        !event.altKey &&
        (event.key === "`" || event.code === "Backquote")
      ) {
        event.preventDefault();
        if (newTerminal.canCreate) newTerminal.create();
        return;
      }
      if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
      // Inside the terminal, Ctrl keys belong to the shell (Ctrl+K, Ctrl+B…), except the app's
      // own search and settings with ⌘ on macOS.
      const inTerminal = (event.target as HTMLElement | null)?.closest?.(".xterm");
      if (inTerminal && !event.metaKey) return;
      const key = event.key.toLowerCase();
      const act = (action: () => void) => {
        event.preventDefault();
        action();
      };
      if (key === "k") act(() => ui.openModal(ui.modal === "search" ? null : "search"));
      else if (key === "n") act(() => newAgent.canCreate && newAgent.create());
      else if (key === ",") act(() => ui.goSettings());
      else if (key === "b") act(ui.toggleLeft);
      else if (key === "j") act(ui.toggleRight);
      else if (key === "/") act(() => ui.openModal(ui.modal === "shortcuts" ? null : "shortcuts"));
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [newAgent, newTerminal, ui]);
}
