import { MoreHorizontal } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
} from "@/components/ui/dropdown-menu";
import { ICON } from "@/lib/icons";
import { useUi, type ChangesSort, type ChangesView } from "@/stores/ui";
import { mainEntries, submenus, type MenuEntry, type RepositoryState } from "./sourceControlEntries";
import { useStashes } from "./useGit";
import type { SourceControl } from "./useSourceControl";

/** The "…" menu of the Changes tab: everything git, the most used first and the rest by topic. */
export function SourceControlMenu({
  git,
  scope,
  ...repository
}: { git: SourceControl; scope: Scope } & Omit<RepositoryState, "hasStashes">) {
  const [open, setOpen] = useState(false);
  const stashes = useStashes(scope, open).data ?? [];
  const openPanelTab = useUi((ui) => ui.openPanelTab);
  const state = { ...repository, hasStashes: stashes.length > 0 };
  const pick = (run: () => unknown) => {
    setOpen(false);
    void run();
  };

  return (
    <div className="relative">
      <Button
        variant="ghost"
        size="icon"
        aria-label={t("More source control actions")}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen((wasOpen) => !wasOpen)}
      >
        <MoreHorizontal size={ICON.sm} />
      </Button>
      <DropdownMenu
        open={open}
        onClose={() => setOpen(false)}
        label={t("Source control actions")}
        align="end"
      >
        <ViewAndSort />
        <DropdownMenuSeparator />
        <Entries entries={mainEntries(git, state)} busy={git.busy} onPick={pick} />
        <DropdownMenuSeparator />
        {submenus(git, state).map(({ label, entries }) => (
          <DropdownMenuSub key={label} label={label} className="pl-7">
            <Entries entries={entries} busy={git.busy} onPick={pick} />
          </DropdownMenuSub>
        ))}
        <DropdownMenuSeparator />
        <DropdownMenuItem className="pl-7" onSelect={() => pick(() => openPanelTab("output"))}>
          {t("Show git output")}
        </DropdownMenuItem>
      </DropdownMenu>
    </div>
  );
}

function Entries({
  entries,
  busy,
  onPick,
}: {
  entries: MenuEntry[];
  busy: boolean;
  onPick: (run: () => unknown) => void;
}) {
  return entries.map((entry, index) =>
    entry === "separator" ? (
      <DropdownMenuSeparator key={index} />
    ) : (
      <DropdownMenuItem
        key={entry.label}
        disabled={busy || entry.off}
        shortcut={entry.count || undefined}
        className="pl-7"
        onSelect={() => onPick(entry.run)}
      >
        {entry.label}
      </DropdownMenuItem>
    ),
  );
}

/** How the changes are listed. */
function ViewAndSort() {
  const { changesView, changesSort, setChangesView, setChangesSort } = useUi();
  const views: { value: ChangesView; label: string }[] = [
    { value: "list", label: t("View as list") },
    { value: "tree", label: t("View as tree") },
  ];
  const sorts: { value: ChangesSort; label: string }[] = [
    { value: "path", label: t("Sort by path") },
    { value: "name", label: t("Sort by name") },
    { value: "status", label: t("Sort by status") },
  ];
  return (
    <DropdownMenuSub label={t("View & sort")} className="pl-7">
      {views.map(({ value, label }) => (
        <DropdownMenuItem key={value} checked={changesView === value} onSelect={() => setChangesView(value)}>
          {label}
        </DropdownMenuItem>
      ))}
      <DropdownMenuSeparator />
      {sorts.map(({ value, label }) => (
        // A tree has an order of its own: folders first, by name.
        <DropdownMenuItem
          key={value}
          checked={changesSort === value}
          disabled={changesView === "tree"}
          onSelect={() => setChangesSort(value)}
        >
          {label}
        </DropdownMenuItem>
      ))}
    </DropdownMenuSub>
  );
}
