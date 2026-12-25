import { ChevronDown, GitBranch } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { useBranches } from "@/app/queries/git";
import { Button } from "@/components/ui/button";
import { DropdownMenu } from "@/components/ui/dropdown-menu";
import { BranchMenuBody } from "@/features/sessions/BranchMenu";
import { ICON } from "@/lib/icons";

/** A branch that opens the list of the project's branches to pick another or, with `onCreate`, a
 *  new one. */
export function BranchDropdown({
  projectId,
  branch,
  label,
  title,
  disabled,
  onPick,
  onCreate,
}: {
  projectId: string;
  branch: string;
  /** What picking one does. */
  label: string;
  title: string;
  disabled?: boolean;
  onPick: (branch: string) => void;
  onCreate?: (branch: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const branches = useBranches(projectId, open);
  const closeAnd = (act: (branch: string) => void) => (name: string) => {
    setOpen(false);
    act(name);
  };
  return (
    <div className="relative flex min-w-0">
      <Button
        variant="ghost"
        size="xs"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("Branch: {branch}", { branch })}
        title={title}
        disabled={disabled}
        onClick={() => setOpen((wasOpen) => !wasOpen)}
        className="min-w-0 shrink px-1"
      >
        <GitBranch size={ICON.xs} className="shrink-0" />
        <span className="truncate font-mono">{branch}</span>
        <ChevronDown size={ICON.xs} className="shrink-0" />
      </Button>
      <DropdownMenu
        open={open}
        onClose={() => setOpen(false)}
        label={label}
        className="max-h-100 w-60 overflow-hidden"
      >
        <BranchMenuBody
          branches={branches.data ?? []}
          selected={branch}
          onPick={closeAnd(onPick)}
          onCreate={onCreate && closeAnd(onCreate)}
        />
      </DropdownMenu>
    </div>
  );
}
