import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

const selectVariants = cva(
  "rounded-md border border-input bg-muted px-2 text-foreground-dim disabled:opacity-50",
  {
    variants: {
      size: {
        default: "h-7.5 text-sm",
        sm: "h-7.5 text-xs",
      },
    },
    defaultVariants: { size: "default" },
  },
);

/** The platform `<select>`, styled like the other fields. */
function NativeSelect({
  className,
  size,
  ...props
}: Omit<ComponentProps<"select">, "size"> & VariantProps<typeof selectVariants>) {
  return <select data-slot="native-select" className={cn(selectVariants({ size }), className)} {...props} />;
}

export { NativeSelect };
