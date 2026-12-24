import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

/** A key or shortcut. Plain by default; `boxed` draws it as a keycap. */
function Kbd({ className, boxed, ...props }: ComponentProps<"kbd"> & { boxed?: boolean }) {
  return (
    <kbd
      data-slot="kbd"
      className={cn(
        "font-sans text-2xs",
        boxed && "rounded border border-border-strong bg-accent px-1.5 text-foreground-subtle",
        className,
      )}
      {...props}
    />
  );
}

export { Kbd };
