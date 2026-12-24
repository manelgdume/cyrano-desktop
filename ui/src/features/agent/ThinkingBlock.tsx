import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";
import { Disclosure } from "./Disclosure";
import { seconds } from "./format";
import { t } from "@/app/i18n";

/** Collapsible "Thought for Ns" line. While `since` is set the agent is still thinking. */
export function ThinkingBlock({
  text,
  durationMs,
  since,
}: {
  text: string;
  durationMs?: number | null;
  since?: number | null;
}) {
  const [open, setOpen] = useState(false);
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!since) return;
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, [since]);

  const label = () => {
    if (since) return t("Thinking for {time}", { time: seconds(now - since) });
    if (durationMs) return t("Thought for {time}", { time: seconds(durationMs) });
    return t("Thought");
  };

  return (
    <Disclosure
      open={open}
      onToggle={() => setOpen((wasOpen) => !wasOpen)}
      summary={<span className={cn(since && "animate-pulse-soft")}>{label()}</span>}
    >
      <p className="m-0 text-sm whitespace-pre-wrap text-foreground-subtle">
        {text.trim() || t("The provider did not return a summary of this reasoning.")}
      </p>
    </Disclosure>
  );
}
