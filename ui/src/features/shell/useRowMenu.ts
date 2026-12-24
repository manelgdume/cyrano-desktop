import { useState, type MouseEvent } from "react";

/** Room, in px, the menu needs from its corner to the edges of the window. */
const MENU = { width: 216, height: 140 };

type RowKind = "project" | "session";

export type RowMenu = ReturnType<typeof useRowMenu>;

/** The menu of a row of the sidebar, from the ⋯ button or a right-click, at a fixed spot in the
 *  window. */
export function useRowMenu() {
  const [open, setOpen] = useState<{ kind: RowKind; id: string; x: number; y: number } | null>(null);

  /** Opens it for a row, from the event that asks for it. */
  const openFor = (kind: RowKind, id: string) => (event: MouseEvent) => {
    event.preventDefault();
    event.stopPropagation();
    const button = event.currentTarget.getBoundingClientRect();
    const [x, y] =
      event.type === "contextmenu" ? [event.clientX, event.clientY] : [button.left, button.bottom + 4];
    // Keep the menu inside the window.
    setOpen({
      kind,
      id,
      x: Math.min(x, window.innerWidth - MENU.width),
      y: Math.min(y, window.innerHeight - MENU.height),
    });
  };

  return { open, openFor, close: () => setOpen(null) };
}
