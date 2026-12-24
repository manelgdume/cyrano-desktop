import { Check, ChevronDown, ListChecks, MessageCircleQuestion, Pencil, type LucideIcon } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuItem } from "@/components/ui/dropdown-menu";
import type { AgentMode } from "@/ipc/api";
import { t, msg } from "@/app/i18n";
import { ICON } from "@/lib/icons";

export const MODES: {
  value: AgentMode;
  label: string;
  icon: LucideIcon;
  hint: string;
  placeholder: string;
}[] = [
  {
    value: "agent",
    label: msg("Agent"),
    icon: Pencil,
    hint: msg("Makes the changes and explains them"),
    placeholder: msg("Ask the agent to change something…"),
  },
  {
    value: "ask",
    label: msg("Ask"),
    icon: MessageCircleQuestion,
    hint: msg("Investigates and answers, no edits"),
    placeholder: msg("Ask a question about the code…"),
  },
  {
    value: "plan",
    label: msg("Plan"),
    icon: ListChecks,
    hint: msg("Proposes a plan you then run"),
    placeholder: msg("Describe what to plan…"),
  },
];

/** The next mode, for Shift+Tab. */
export function nextMode(mode: AgentMode): AgentMode {
  const index = MODES.findIndex((candidate) => candidate.value === mode);
  return MODES[(index + 1) % MODES.length]!.value;
}

/** Agent, ask or plan, in the composer. */
export function ModeMenu({ mode, onPick }: { mode: AgentMode; onPick: (mode: AgentMode) => void }) {
  const [open, setOpen] = useState(false);
  const current = MODES.find((candidate) => candidate.value === mode) ?? MODES[0]!;
  const Icon = current.icon;
  return (
    <div className="relative">
      <Button
        variant="ghost"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("Mode: {mode}", { mode: t(current.label) })}
        title={t("Mode (Shift+Tab)")}
        onClick={() => setOpen((wasOpen) => !wasOpen)}
        className="h-7.5 px-2 text-foreground-dim"
      >
        <Icon size={ICON.sm} className="shrink-0" />
        {t(current.label)}
        <ChevronDown size={ICON.xs} className="shrink-0 text-muted-foreground" />
      </Button>
      <DropdownMenu open={open} onClose={() => setOpen(false)} label={t("Mode")} side="top" className="w-72">
        {MODES.map((listed) => (
          <DropdownMenuItem
            key={listed.value}
            icon={<listed.icon size={ICON.sm} className="text-muted-foreground" />}
            shortcut={
              listed.value === mode ? <Check size={ICON.sm} className="text-foreground" /> : undefined
            }
            onSelect={() => {
              setOpen(false);
              onPick(listed.value);
            }}
            className="h-auto py-1.5"
          >
            <span className="flex flex-col">
              <span>{t(listed.label)}</span>
              <span className="text-xs text-muted-foreground">{t(listed.hint)}</span>
            </span>
          </DropdownMenuItem>
        ))}
      </DropdownMenu>
    </div>
  );
}
