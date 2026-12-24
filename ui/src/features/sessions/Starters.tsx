import { Bug, Compass, GitCommitHorizontal, ListChecks, type LucideIcon } from "lucide-react";
import { msg, t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import type { AgentMode } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { AnimatePresence, motion, rise, slow } from "@/lib/motion";

export interface Starter {
  icon: LucideIcon;
  label: string;
  /** What it writes in the input; render it through `t()`. */
  prompt: string;
  mode: AgentMode;
}

const STARTERS: Starter[] = [
  {
    icon: Compass,
    label: msg("Explain the project"),
    prompt: msg("Explain how this project is organised and how its main parts work together."),
    mode: "ask",
  },
  {
    icon: Bug,
    label: msg("Find and fix a bug"),
    prompt: msg("Look for a real bug in this project, explain it and fix it."),
    mode: "agent",
  },
  {
    icon: ListChecks,
    label: msg("Plan an improvement"),
    prompt: msg("Propose a plan for the improvement this project needs most."),
    mode: "plan",
  },
  {
    icon: GitCommitHorizontal,
    label: msg("Review the last commits"),
    prompt: msg("Review the last commits and point out anything that could break."),
    mode: "ask",
  },
];

/** Ideas under the input of a new session. Picking one writes it there, to edit or send. */
export function Starters({ open, onPick }: { open: boolean; onPick: (starter: Starter) => void }) {
  return (
    <AnimatePresence>
      {open && (
        <motion.ul
          key="starters"
          aria-label={t("Ideas to start")}
          exit={rise.exit}
          className="m-0 flex list-none flex-wrap justify-center gap-2 p-0"
        >
          {STARTERS.map((starter, index) => (
            <motion.li
              key={starter.label}
              initial={rise.initial}
              animate={rise.animate}
              transition={{ ...slow, delay: 0.12 + index * 0.05 }}
            >
              <Button
                variant="outline"
                size="xs"
                onClick={() => onPick(starter)}
                className="rounded-full border-input bg-card font-normal"
              >
                <starter.icon size={ICON.sm} className="shrink-0 text-muted-foreground" />
                {t(starter.label)}
              </Button>
            </motion.li>
          ))}
        </motion.ul>
      )}
    </AnimatePresence>
  );
}
