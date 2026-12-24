import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

const badgeVariants = cva("inline-flex shrink-0 items-center justify-center text-2xs whitespace-nowrap", {
  variants: {
    variant: {
      /** A label on an item (a plugin's kind, a ref). */
      outline: "rounded border border-input px-1.5 text-muted-foreground",
      /** A count. */
      secondary: "h-4.5 min-w-4.5 rounded-lg bg-accent px-1.25 text-foreground-dim",
      /** A count that needs the user. */
      attention: "h-4 min-w-4 rounded-lg bg-attention px-1 font-semibold text-status-permission",
    },
  },
  defaultVariants: { variant: "outline" },
});

function Badge({
  className,
  variant,
  ...props
}: ComponentProps<"span"> & VariantProps<typeof badgeVariants>) {
  return <span data-slot="badge" className={cn(badgeVariants({ variant }), className)} {...props} />;
}

export { Badge, badgeVariants };
