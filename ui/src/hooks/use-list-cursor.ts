import { useState, type KeyboardEvent } from "react";

/** The row picked with the arrow keys in a searchable list of `count`; it goes round at the ends.
 *  Enter calls `onEnter` with it. */
export function useListCursor(count: number, onEnter: (index: number) => void) {
  const [cursor, setCursor] = useState(0);
  // The list gets shorter as the search narrows it.
  const at = Math.min(cursor, Math.max(0, count - 1));
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (count) setCursor((at + (event.key === "ArrowDown" ? 1 : count - 1)) % count);
    } else if (event.key === "Enter") {
      event.preventDefault();
      onEnter(at);
    }
  };
  return { at, setCursor, onKeyDown };
}
