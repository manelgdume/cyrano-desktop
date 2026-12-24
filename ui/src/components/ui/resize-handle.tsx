import { useRef, type KeyboardEvent, type PointerEvent } from "react";
import { cn } from "@/lib/utils";

/** Arrow keys move the edge this many pixels. */
const KEY_STEP = 16;

/**
 * A vertical drag handle on one edge of a panel. `edge` is the side of the panel it sits on:
 * dragging away from the panel widens it. Arrow keys resize in 16px steps when focused.
 */
export function ResizeHandle({
  label,
  edge,
  width,
  min,
  max,
  onResize,
  onReset,
}: {
  label: string;
  edge: "left" | "right";
  width: number;
  min: number;
  max: number;
  onResize: (width: number) => void;
  /** Double click: back to the width it had at first. */
  onReset: () => void;
}) {
  const drag = useRef<{ x: number; width: number } | null>(null);
  const sign = edge === "right" ? 1 : -1;

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { x: event.clientX, width };
    document.body.style.cursor = "col-resize";
    document.body.style.userSelect = "none";
  };
  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    if (drag.current) onResize(drag.current.width + sign * (event.clientX - drag.current.x));
  };
  const end = () => {
    drag.current = null;
    document.body.style.cursor = "";
    document.body.style.userSelect = "";
  };
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    onResize(width + (event.key === "ArrowRight" ? KEY_STEP : -KEY_STEP) * sign);
  };

  return (
    <div
      data-slot="resize-handle"
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      aria-valuenow={width}
      aria-valuemin={min}
      aria-valuemax={max}
      tabIndex={0}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={end}
      onPointerCancel={end}
      onKeyDown={onKeyDown}
      onDoubleClick={onReset}
      className={cn(
        "group absolute top-0 bottom-2 z-10 flex w-2 cursor-col-resize justify-center outline-none",
        edge === "right" ? "-right-1" : "-left-1",
      )}
    >
      {/* Only the cursor shows the edge on hover; the line marks keyboard focus. */}
      <span className="h-full w-px bg-transparent group-focus-visible:bg-muted-foreground" />
    </div>
  );
}
