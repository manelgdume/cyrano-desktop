import { t } from "@/app/i18n";
import { BranchDropdown } from "./BranchDropdown";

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
  return (
    <BranchDropdown
      projectId={projectId}
      branch={branch}
      label={t("Switch branch")}
      title={
        disabled
          ? t("Wait for the agent to finish before switching branches")
          : t("Switch or create a branch")
      }
      disabled={disabled}
      onPick={(name) => {
        if (name !== branch) onSwitch(name);
      }}
      onCreate={(name) => onSwitch(name, { create: true })}
    />
  );
}
