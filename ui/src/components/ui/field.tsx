import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

/** A control under its name, with what else there is to know about it. */
function Field({
  label,
  hint,
  className,
  children,
}: {
  label: string;
  hint?: ReactNode;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div data-slot="field" className={cn("flex min-w-0 flex-col gap-1", className)}>
      <label className="flex flex-col gap-1">
        <span className="text-xs text-foreground-dim">{label}</span>
        {children}
      </label>
      {hint && <p className="m-0 text-2xs text-muted-foreground">{hint}</p>}
    </div>
  );
}

export { Field };
