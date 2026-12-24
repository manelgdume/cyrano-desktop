/** Marks an element with `data-scrolling` while it scrolls (and briefly after), so the CSS can
 *  show its scrollbar only then or under the pointer. Returns a function that stops it. */
export function revealScrollbarsOnScroll(): () => void {
  const timers = new WeakMap<Element, number>();
  const onScroll = (event: Event) => {
    const scrolled = event.target instanceof Element ? event.target : document.scrollingElement;
    if (!scrolled) return;
    scrolled.setAttribute("data-scrolling", "");
    window.clearTimeout(timers.get(scrolled));
    timers.set(
      scrolled,
      window.setTimeout(() => scrolled.removeAttribute("data-scrolling"), 900),
    );
  };
  document.addEventListener("scroll", onScroll, { capture: true, passive: true });
  return () => document.removeEventListener("scroll", onScroll, { capture: true });
}
