import { ChevronDown, GitBranch } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { useBranches } from "@/app/queries/git";
import { Button } from "@/components/ui/button";
import { DropdownMenu } from "@/components/ui/dropdown-menu";
import { BranchMenuBody } from "@/features/sessions/BranchMenu";
import { ICON } from "@/lib/icons";

/** The branch of the project folder: opens a list to switch to another, or create one. */
export function BranchSwitcher({
  projectId,
  branch,
  disabled,
  onSwitch,
}: {
  projectId: string;
  branch: string;
  disabled: boolean;
  onSwitch: (branch: string, options?: { create: boolean }) => void;
}) {
  const [open, setOpen] = useState(false);
  const branches = useBranches(projectId, open);
  return (
    <div className="relative flex min-w-0">
      <Button
        variant="ghost"
        size="xs"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("Branch: {branch}", { branch })}
        title={
          disabled
            ? t("Wait for the agent to finish before switching branches")
            : t("Switch or create a branch")
        }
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
        label={t("Switch branch")}
        className="max-h-100 w-60 overflow-hidden"
      >
        <BranchMenuBody
          branches={branches.data ?? []}
          selected={branch}
          onPick={(name) => {
            setOpen(false);
            if (name !== branch) onSwitch(name);
          }}
          onCreate={(name) => {
            setOpen(false);
            onSwitch(name, { create: true });
          }}
        />
      </DropdownMenu>
    </div>
  );
}
