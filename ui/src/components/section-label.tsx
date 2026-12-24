import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

/** The small uppercase heading over a list of a page or a panel. */
export function SectionLabel({ className, ...props }: ComponentProps<"span">) {
  return (
    <span
      className={cn("text-2xs font-semibold tracking-wider text-foreground-subtle uppercase", className)}
      {...props}
    />
  );
}
