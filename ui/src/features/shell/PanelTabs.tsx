import { X, type LucideIcon } from "lucide-react";
import { t } from "@/app/i18n";
import { useCloseTerminal, useTerminals } from "@/app/queries/terminals";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";
import { AnimatePresence, glide, motion } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { terminalId, useUi, type PanelTab } from "@/stores/ui";
import { describeTab } from "./panelTabInfo";

/** The tabs open in the side panel; `changed` is how many files have changes. */
export function PanelTabs({ current, changed }: { current: PanelTab | null; changed: number }) {
  const tabs = useUi((ui) => ui.panelTabs);
  const openTab = useUi((ui) => ui.openPanelTab);
  const closeTab = useUi((ui) => ui.closePanelTab);
  const terminals = useTerminals().data;
  const closeTerminal = useCloseTerminal();

  const close = (tab: PanelTab) => {
    closeTab(tab);
    // A terminal tab owns its shell: closing it ends the process.
    const id = terminalId(tab);
    if (id) closeTerminal.mutate(id);
  };

  return (
    <div
      role="tablist"
      aria-label={t("Panel tabs")}
      className="flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto scrollbar-none"
    >
      <AnimatePresence initial={false} mode="popLayout">
        {tabs.map((tab) => {
          const selected = tab === current;
          return (
            <motion.div
              key={tab}
              initial={{ opacity: 0, scale: 0.9 }}
              animate={{ opacity: 1, scale: 1 }}
              exit={{ opacity: 0, scale: 0.9 }}
              transition={glide}
              className={cn(
                "group relative flex h-7 shrink-0 items-center rounded-md",
                selected
                  ? "bg-active text-foreground"
                  : "text-foreground-subtle hover:bg-hover hover:text-foreground",
              )}
            >
              <Tab
                {...describeTab(tab, terminals)}
                selected={selected}
                count={tab === "changes" ? changed : undefined}
                onSelect={() => openTab(tab)}
                onClose={() => close(tab)}
              />
            </motion.div>
          );
        })}
      </AnimatePresence>
    </div>
  );
}

function Tab({
  name,
  icon: Icon,
  selected,
  count,
  onSelect,
  onClose,
}: {
  name: string;
  icon: LucideIcon;
  selected: boolean;
  /** Shown after the name; not a zero. */
  count?: number;
  onSelect: () => void;
  onClose: () => void;
}) {
  return (
    <>
      <button
        type="button"
        role="tab"
        aria-selected={selected}
        onClick={onSelect}
        title={name}
        className="flex h-7 max-w-40 items-center gap-1.5 pr-1 pl-2 text-xs text-inherit"
      >
        <Icon size={ICON.sm} />
        <span className="truncate">{name}</span>
        {!!count && <span className="text-2xs text-muted-foreground">{count}</span>}
      </button>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t("Close {name}", { name })}
        onClick={onClose}
        className={cn(
          "mr-1 rounded",
          !selected && "opacity-0 group-hover:opacity-100 focus-visible:opacity-100",
        )}
      >
        <X size={ICON.xs} />
      </Button>
    </>
  );
}
