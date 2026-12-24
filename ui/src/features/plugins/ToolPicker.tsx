import { ChevronDown, Wrench } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { CheckboxItem } from "@/components/ui/checkbox";
import { DropdownMenu, DropdownMenuLabel, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import type { Plugin } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { hookToolGroups, isFor, toolLabels, withTool } from "./hookTools";

/** Chooses the tools a hook is for: any, or some of them. */
export function ToolPicker({
  tools,
  plugins,
  onChange,
}: {
  /** Names or patterns; none for any tool. */
  tools: string[];
  /** The ones installed, whose servers can be chosen. */
  plugins: Plugin[];
  onChange: (tools: string[]) => void;
}) {
  const [open, setOpen] = useState(false);
  const names = toolLabels(tools, plugins) ?? t("Any tool");
  return (
    <div className="relative flex min-w-0 flex-col gap-1">
      <span className="text-xs text-foreground-dim">{t("For which tools")}</span>
      <Button
        variant="outline"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={t("For which tools: {names}", { names })}
        onClick={() => setOpen(!open)}
        className="h-8 justify-start px-2.5 text-sm"
      >
        <span className="min-w-0 flex-1 truncate text-left">{names}</span>
        <ChevronDown size={ICON.xs} className="shrink-0 text-muted-foreground" />
      </Button>
      <DropdownMenu
        open={open}
        onClose={() => setOpen(false)}
        role="dialog"
        label={t("For which tools")}
        className="max-h-96 w-80 overflow-y-auto"
      >
        <CheckboxItem
          icon={<Wrench size={ICON.sm} />}
          label={t("Any tool")}
          checked={tools.length === 0}
          // There is always something chosen: another tool takes this off.
          disabled={tools.length === 0}
          onCheckedChange={() => onChange([])}
        />
        {hookToolGroups(plugins).map((group) => (
          <div key={group.label} role="group" aria-label={group.label} className="flex flex-col">
            <DropdownMenuSeparator />
            <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
            {group.tools.map((tool) => (
              <CheckboxItem
                key={tool.names.join()}
                icon={<tool.icon size={ICON.sm} />}
                label={tool.label}
                hint={tool.hint}
                checked={isFor(tools, tool)}
                disabled={isFor(tools, tool) && !tool.names.some((name) => tools.includes(name))}
                onCheckedChange={(chosen) => onChange(withTool(tools, tool, chosen))}
              />
            ))}
          </div>
        ))}
      </DropdownMenu>
    </div>
  );
}
