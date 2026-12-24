import { ChevronRight } from "lucide-react";
import type { ReactNode } from "react";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";

/**
 * A line of muted text in the feed that unfolds what is behind it (a tool's output, a diff,
 * the reasoning), indented under a thin rule. Without `children` it is plain text.
 */
export function Disclosure({
  summary,
  open,
  onToggle,
  children,
  className,
}: {
  summary: ReactNode;
  open: boolean;
  onToggle: () => void;
  children?: ReactNode;
  className?: string;
}) {
  const expandable = children != null && children !== false;
  return (
    <div className={cn("flex min-w-0 flex-col", className)}>
      <button
        type="button"
        aria-expanded={expandable ? open : undefined}
        onClick={() => expandable && onToggle()}
        className={cn(
          "group/disclosure flex max-w-full min-w-0 items-center gap-1.5 self-start py-0.5 text-left text-sm text-muted-foreground transition-colors",
          expandable ? "hover:text-foreground-dim" : "cursor-default",
        )}
      >
        {summary}
        {expandable && (
          <ChevronRight
            size={ICON.sm}
            aria-hidden
            className={cn(
              "shrink-0 opacity-0 transition group-hover/disclosure:opacity-100 group-focus-visible/disclosure:opacity-100",
              open && "rotate-90 opacity-100",
            )}
          />
        )}
      </button>
      {expandable && (
        <Collapse open={open}>
          <div className="mt-1.5 mb-0.5 ml-1.5 border-l border-border pl-3.5">{children}</div>
        </Collapse>
      )}
    </div>
  );
}
