import { Gauge } from "lucide-react";
import { t } from "@/app/i18n";
import type { Model, Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";

/** How much of the model's window the conversation takes. */
export function ContextMeter({ session, model }: { session?: Session; model?: Model }) {
  const tokens = session?.contextTokens ?? 0;
  const percent = model?.contextWindow ? Math.min(100, Math.round((tokens / model.contextWindow) * 100)) : 0;
  return (
    <span
      role="img"
      aria-label={t("Context used: {pct}%", { pct: percent })}
      title={session ? t("{count} tokens in context", { count: tokens.toLocaleString() }) : undefined}
      className="flex h-7.5 items-center gap-1.5 px-2 font-mono text-xs text-muted-foreground"
    >
      <Gauge size={ICON.sm} />
      {percent}%
    </span>
  );
}
