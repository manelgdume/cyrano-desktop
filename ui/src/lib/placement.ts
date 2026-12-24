/** A stretch of the screen along one axis, in px. */
export interface Span {
  start: number;
  end: number;
}

/** Space kept, in px, between a menu that had to move and the edges it moved away from. */
export const EDGE = 8;

/** Where something of `size` that would start at `start` goes to stay within `bounds`: where it
 *  was if it fits there, else moved the least, and made smaller only when there is no room. */
export function fitWithin(start: number, size: number, bounds: Span): { start: number; size: number } {
  if (start >= bounds.start && start + size <= bounds.end) return { start, size };
  const fitted = Math.min(size, bounds.end - bounds.start - 2 * EDGE);
  const last = bounds.end - EDGE - fitted;
  return { start: Math.max(bounds.start + EDGE, Math.min(start, last)), size: fitted };
}

/** Where what can be seen of the children of `element` starts: the window, less what the panels
 *  around it cut off at the top. */
export function visibleTop(element: Element): number {
  let top = 0;
  for (let panel = element.parentElement; panel; panel = panel.parentElement) {
    if (getComputedStyle(panel).overflowY !== "visible")
      top = Math.max(top, panel.getBoundingClientRect().top);
  }
  return top;
}

/** What can be seen of the children of `element` from side to side: the window, less what the
 *  panels around it cut off. */
export function visibleWidth(element: Element): Span {
  const visible = { start: 0, end: window.innerWidth };
  for (let panel = element.parentElement; panel; panel = panel.parentElement) {
    if (getComputedStyle(panel).overflowX === "visible") continue;
    const { left, right } = panel.getBoundingClientRect();
    visible.start = Math.max(visible.start, left);
    visible.end = Math.min(visible.end, right);
  }
  return visible;
}
