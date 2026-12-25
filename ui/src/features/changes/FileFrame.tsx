import { X } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";

/** How the text of a file looks. */
export const FILE_TEXT = "h-full px-5 py-3 font-mono leading-5.25 ligatures-none tab-4";

/** A file in the center view: its path and what can be done with it over the content, and how it
 *  is and its branch under it. */
export function FileFrame({
  path,
  actions,
  status,
  branch,
  children,
}: {
  path: string;
  actions?: ReactNode;
  status?: string;
  branch?: string | null;
  children: ReactNode;
}) {
  const closeFile = useUi((ui) => ui.closeFile);
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex h-11 shrink-0 items-center gap-2 border-b border-border px-4">
        <span className="min-w-0 flex-1 truncate font-mono text-xs text-foreground-dim" title={path}>
          {path}
        </span>
        {actions}
        <Button variant="ghost" size="icon" aria-label={t("Close file")} onClick={closeFile}>
          <X size={ICON.sm} />
        </Button>
      </div>
      <div className="min-h-0 flex-1 overflow-auto bg-card">{children}</div>
      <div className="flex h-8.5 shrink-0 items-center justify-between gap-3 border-t border-border px-5 text-xs text-muted-foreground">
        <span role="status">{status}</span>
        <span className="font-mono">{branch}</span>
      </div>
    </div>
  );
}

export function FileNote({ children }: { children: string }) {
  return <p className="m-4 text-foreground-subtle">{children}</p>;
}
