import { Check, Circle, CircleDot, Hourglass, MessageCircle, ShieldAlert, Square } from "lucide-react";
import type { SessionStatus } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { GlyphSwap } from "@/lib/motion";
import { STATUS } from "./status";

/** Small status glyph used in the sidebar and the tabs; swaps with a scale-fade when it changes. */
export function StatusIcon({ status }: { status: SessionStatus }) {
  return (
    <GlyphSwap id={status}>
      <Glyph status={status} />
    </GlyphSwap>
  );
}

function Glyph({ status }: { status: SessionStatus }) {
  const color = STATUS[status].color;
  const props = { size: ICON.sm, color, strokeWidth: 2, "aria-hidden": true } as const;
  switch (status) {
    case "running":
      return <CircleDot {...props} className="animate-pulse-soft" />;
    case "needs_permission":
      return <ShieldAlert {...props} />;
    case "waiting_user":
      return <MessageCircle {...props} />;
    case "done":
      return <Check {...props} />;
    case "stopped":
      return <Square {...props} size={ICON.xs} />;
    case "queued":
      return <Hourglass {...props} />;
    default:
      return <Circle {...props} />;
  }
}
