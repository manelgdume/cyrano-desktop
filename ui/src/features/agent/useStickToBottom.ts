import { useEffect, useLayoutEffect, useRef } from "react";

/** How far from the end, in px, still counts as being there. */
const NEAR_END = 80;

/** Keeps a scrolling box at its end as its content grows, until the user scrolls up. Another
 *  `id` (what the box shows) starts at the end again. */
export function useStickToBottom(id: string) {
  const box = useRef<HTMLDivElement>(null);
  const stick = useRef(true);
  const onScroll = () => {
    if (!box.current) return;
    const { scrollHeight, scrollTop, clientHeight } = box.current;
    stick.current = scrollHeight - scrollTop - clientHeight < NEAR_END;
  };
  useLayoutEffect(() => {
    if (box.current && stick.current) box.current.scrollTop = box.current.scrollHeight;
  });
  useEffect(() => {
    stick.current = true;
  }, [id]);
  return { box, onScroll };
}
