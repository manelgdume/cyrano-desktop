import { Check, Plus, Terminal } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuItem, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import type { NewTerminal } from "@/features/terminal/useNewTerminal";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";
import { FIXED_TABS } from "./panelTabInfo";

/** The "+" at the end of the tabs: what can be opened in the side panel. */
export function OpenTabMenu({ newTerminal }: { newTerminal: NewTerminal }) {
  const tabs = useUi((ui) => ui.panelTabs);
  const openTab = useUi((ui) => ui.openPanelTab);
  const [open, setOpen] = useState(false);
  const pick = (action: () => void) => () => {
    setOpen(false);
    action();
  };
  return (
    <div className="relative">
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("Open in side panel")}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        <Plus size={ICON.sm} />
      </Button>
      <DropdownMenu
        open={open}
        onClose={() => setOpen(false)}
        label={t("Open in side panel")}
        align="end"
        className="w-52"
      >
        {FIXED_TABS.map(({ tab, label, icon: Icon }, index) => (
          <DropdownMenuItem
            key={tab}
            autoFocus={index === 0}
            icon={<Icon size={ICON.sm} />}
            shortcut={tabs.includes(tab) ? <Check size={ICON.sm} /> : undefined}
            onSelect={pick(() => openTab(tab))}
          >
            {t(label)}
          </DropdownMenuItem>
        ))}
        <DropdownMenuSeparator />
        <DropdownMenuItem
          icon={<Terminal size={ICON.sm} />}
          shortcut="Ctrl `"
          disabled={!newTerminal.canCreate || newTerminal.pending}
          onSelect={pick(() => newTerminal.create())}
        >
          {t("New terminal")}
        </DropdownMenuItem>
      </DropdownMenu>
    </div>
  );
}
