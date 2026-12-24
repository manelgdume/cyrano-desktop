import { Minus, Plus, Undo2 } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import type { FileChange } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { AnimatePresence, Row } from "@/lib/motion";
import { useUi } from "@/stores/ui";
import { ChangeGroup } from "./ChangeGroup";
import type { SourceControl } from "./useSourceControl";

const pathsOf = (files: FileChange[]) => files.map((file) => file.path);

/** What is staged and what is not, each file with its actions; or that there is nothing. */
export function ChangeGroups({
  git,
  changes = [],
  loaded,
}: {
  git: SourceControl;
  changes?: FileChange[];
  /** The changes are the ones there are, not some still to come or that failed to. */
  loaded: boolean;
}) {
  const staged = changes.filter((change) => change.staged);
  const unstaged = changes.filter((change) => !change.staged);
  return (
    <AnimatePresence initial={false}>
      {staged.length > 0 && (
        <Row key="staged">
          <div className="pt-3">
            <ChangeGroup
              label={t("Staged changes")}
              items={staged}
              headAction={{
                label: t("Unstage all changes"),
                icon: <Minus size={ICON.sm} />,
                run: () => git.change("unstage"),
              }}
              rowActions={({ path, files }) => [
                {
                  label: t("Unstage {path}", { path }),
                  icon: <Minus size={ICON.sm} />,
                  run: () => git.change("unstage", pathsOf(files)),
                },
              ]}
            />
          </div>
        </Row>
      )}
      {unstaged.length > 0 && (
        <Row key="unstaged">
          <div className="pt-3">
            <ChangeGroup
              label={t("Changes")}
              items={unstaged}
              headAction={{
                label: t("Stage all changes"),
                icon: <Plus size={ICON.sm} />,
                run: () => git.change("stage"),
              }}
              rowActions={({ type, path, files }) => [
                {
                  label: t("Discard changes in {path}", { path }),
                  icon: <Undo2 size={ICON.sm} />,
                  run: () => git.discard(pathsOf(files), type === "folder" ? path : undefined),
                },
                {
                  label: t("Stage {path}", { path }),
                  icon: <Plus size={ICON.sm} />,
                  run: () => git.change("stage", pathsOf(files)),
                },
              ]}
            />
          </div>
        </Row>
      )}
      {loaded && changes.length === 0 && (
        <Row key="clean">
          <CleanTree />
        </Row>
      )}
    </AnimatePresence>
  );
}

function CleanTree() {
  const openPanelTab = useUi((ui) => ui.openPanelTab);
  return (
    <div className="flex flex-col items-start gap-2 px-2.5 pt-4 pb-1">
      <p className="m-0 text-sm text-foreground-subtle">{t("No changes. The working tree is clean.")}</p>
      <Button variant="outline" size="xs" onClick={() => openPanelTab("files")} className="border-input">
        {t("View all files")}
      </Button>
    </div>
  );
}
