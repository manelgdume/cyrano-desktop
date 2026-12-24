import { FolderOpen } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { useAddProjectDialog } from "@/features/projects/useAddProjectDialog";
import { ICON } from "@/lib/icons";

/** What a new session shows over the input. */
export function Landing({ hasProject }: { hasProject: boolean }) {
  if (!hasProject) return <Welcome />;
  return (
    <h2 className="m-0 max-w-full text-center text-display font-medium tracking-tight text-balance">
      {t("What should we work on?")}
    </h2>
  );
}

/** The first time, before there is any project. */
function Welcome() {
  const createProject = useAddProjectDialog();
  return (
    <div className="flex flex-col items-center gap-4 text-center">
      <h2 className="m-0 text-display font-medium tracking-tight">{t("Start with a project")}</h2>
      <p className="m-0 max-w-sm text-foreground-subtle">
        {t(
          "Pick a local folder. Agents work on it in their own branches, and your code never leaves your machine unless you send it to a provider.",
        )}
      </p>
      <Button onClick={createProject.pick} className="gap-2 px-3.5">
        <FolderOpen size={ICON.sm} />
        {t("Open folder…")}
      </Button>
    </div>
  );
}
