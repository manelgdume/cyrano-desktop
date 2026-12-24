import { Check, ChevronDown, GitBranch, Plus } from "lucide-react";
import { useState, type ReactNode } from "react";
import { t } from "@/app/i18n";
import { MenuSearch } from "@/components/menu-search";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
} from "@/components/ui/dropdown-menu";
import { useListCursor } from "@/hooks/use-list-cursor";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import type { Branch } from "@/ipc/api";

/**
 * The branch a new session's worktree starts from, local or remote, in the composer. `value`
 * `null` is the branch checked out in the project folder.
 */
export function BranchMenu({
  branches,
  value,
  onPick,
}: {
  branches: Branch[];
  value: string | null;
  onPick: (name: string | null) => void;
}) {
  const [open, setOpen] = useState(false);
  const current = branches.find((branch) => branch.current)?.name ?? null;
  const shown = value ?? current;
  if (!shown) return null;
  return (
    <div className="relative min-w-0">
      <Button
        variant="ghost"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("Start from branch: {branch}", { branch: shown })}
        title={t("Branch the agent's worktree starts from")}
        onClick={() => setOpen((wasOpen) => !wasOpen)}
        className="h-7.5 max-w-56 px-2 text-foreground-dim"
      >
        <GitBranch size={ICON.sm} className="shrink-0" />
        <span className="truncate">{shown}</span>
        <ChevronDown size={ICON.xs} className="shrink-0 text-muted-foreground" />
      </Button>
      <DropdownMenu
        open={open}
        onClose={() => setOpen(false)}
        label={t("Start from branch")}
        side="top"
        className="w-72 max-h-100 overflow-hidden"
      >
        <BranchMenuBody
          branches={branches}
          selected={shown}
          onPick={(name) => {
            setOpen(false);
            onPick(name === current ? null : name);
          }}
        />
      </DropdownMenu>
    </div>
  );
}

/** What tells a branch apart in the list: a check on the one in use, a word on the checked-out one. */
function branchMark(branch: Branch, selected: string): ReactNode {
  if (branch.name === selected) return <Check size={ICON.sm} className="text-foreground" />;
  return branch.current ? t("current") : undefined;
}

/** Search and list of branches. Mounted each time the menu opens, so the search starts empty.
 *  With `onCreate`, a name that no branch has can be created. */
export function BranchMenuBody({
  branches,
  selected,
  onPick,
  onCreate,
}: {
  branches: Branch[];
  selected: string;
  onPick: (name: string) => void;
  onCreate?: (name: string) => void;
}) {
  const [query, setQuery] = useState("");
  const search = query.trim().toLowerCase();
  const found = branches.filter((branch) => branch.name.toLowerCase().includes(search));
  const groups = [
    { label: t("Local"), list: found.filter((branch) => !branch.remote) },
    { label: t("Remote branches"), list: found.filter((branch) => branch.remote) },
  ].filter((group) => group.list.length > 0);
  const matches = groups.flatMap((group) => group.list);
  const typed = query.trim();
  const create =
    onCreate && typed && !branches.some((branch) => branch.name === typed) ? () => onCreate(typed) : null;
  /** Rows the arrow keys go through; creating comes last. */
  const rows = matches.length + (create ? 1 : 0);
  const { at, setCursor, onKeyDown } = useListCursor(rows, (index) => {
    if (matches[index]) onPick(matches[index].name);
    else create?.();
  });

  return (
    <>
      <MenuSearch
        label={onCreate ? t("Search or create a branch") : t("Search branches")}
        value={query}
        onChange={(text) => {
          setQuery(text);
          setCursor(0);
        }}
        onKeyDown={onKeyDown}
      />
      <div className="-mx-1 flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pt-1">
        {rows === 0 && (
          <p className="m-0 px-2 py-2 text-sm text-muted-foreground">
            {t("No branches match “{query}”.", { query })}
          </p>
        )}
        {groups.map((group, groupIndex) => (
          <div key={group.label} className="flex flex-col gap-px">
            {groupIndex > 0 && <DropdownMenuSeparator />}
            <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
            {group.list.map((branch) => {
              const index = matches.indexOf(branch);
              return (
                <div
                  key={branch.name}
                  onMouseEnter={() => setCursor(index)}
                  className={cn("flex flex-col rounded-md", index === at && "bg-hover")}
                >
                  <DropdownMenuItem
                    title={branch.name}
                    onSelect={() => onPick(branch.name)}
                    shortcut={branchMark(branch, selected)}
                  >
                    {branch.name}
                  </DropdownMenuItem>
                </div>
              );
            })}
          </div>
        ))}
        {create && (
          <>
            {matches.length > 0 && <DropdownMenuSeparator />}
            <div
              onMouseEnter={() => setCursor(matches.length)}
              className={cn("flex flex-col rounded-md", at === matches.length && "bg-hover")}
            >
              <DropdownMenuItem icon={<Plus size={ICON.sm} />} onSelect={create}>
                {t("Create branch “{name}”", { name: typed })}
              </DropdownMenuItem>
            </div>
          </>
        )}
      </div>
    </>
  );
}
