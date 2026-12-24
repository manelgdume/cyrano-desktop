import {
  ArrowUpFromLine,
  ChevronDown,
  GitCommitHorizontal,
  ListChecks,
  Pencil,
  RefreshCw,
  Undo2,
} from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuItem, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import type { SourceControl } from "./useSourceControl";

/** The arrow next to the commit button: every other way to commit, and to fix the last one. */
export function CommitMenu({
  git,
  dirty,
  staged,
  quiet,
}: {
  git: SourceControl;
  /** There are changes to commit. */
  dirty: boolean;
  /** Some are staged. */
  staged: boolean;
  /** The button beside it is off: the arrow must not outshine it. */
  quiet: boolean;
}) {
  const [open, setOpen] = useState(false);
  const pick = (action: () => unknown) => () => {
    setOpen(false);
    void action();
  };
  return (
    <div className="relative">
      <Button
        aria-label={t("More ways to commit")}
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={git.busy}
        onClick={() => setOpen((wasOpen) => !wasOpen)}
        className={cn(
          "rounded-l-none px-2",
          quiet && "bg-accent text-muted-foreground hover:bg-active hover:text-foreground",
        )}
      >
        <ChevronDown size={ICON.sm} />
      </Button>
      <DropdownMenu
        open={open}
        onClose={() => setOpen(false)}
        label={t("More ways to commit")}
        align="end"
        className="w-60"
      >
        <DropdownMenuItem
          autoFocus
          icon={<GitCommitHorizontal size={ICON.sm} />}
          disabled={!dirty}
          onSelect={pick(() => git.commit())}
        >
          {staged ? t("Commit staged") : t("Commit")}
        </DropdownMenuItem>
        <DropdownMenuItem
          icon={<ListChecks size={ICON.sm} />}
          disabled={!dirty}
          onSelect={pick(() => git.commit({ all: true }))}
        >
          {t("Commit all")}
        </DropdownMenuItem>
        <DropdownMenuItem
          icon={<ArrowUpFromLine size={ICON.sm} />}
          disabled={!dirty}
          onSelect={pick(() => git.commit({ then: "push" }))}
        >
          {t("Commit & push")}
        </DropdownMenuItem>
        <DropdownMenuItem
          icon={<RefreshCw size={ICON.sm} />}
          disabled={!dirty}
          onSelect={pick(() => git.commit({ then: "sync" }))}
        >
          {t("Commit & sync")}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem icon={<Pencil size={ICON.sm} />} onSelect={pick(() => git.amend())}>
          {t("Amend last commit")}
        </DropdownMenuItem>
        <DropdownMenuItem icon={<Undo2 size={ICON.sm} />} onSelect={pick(git.undo)}>
          {t("Undo last commit")}
        </DropdownMenuItem>
      </DropdownMenu>
    </div>
  );
}
