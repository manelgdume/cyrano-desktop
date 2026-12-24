import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

const inputVariants = cva("min-w-0 text-foreground disabled:opacity-50", {
  variants: {
    variant: {
      default: "rounded-md border border-input bg-muted px-2.5 focus-visible:border-input-focus",
      /** No box: for a field inside a bar or card that draws its own. */
      ghost: "flex-1 bg-transparent p-0",
    },
    size: {
      default: "h-8 text-sm",
      sm: "h-7.5 text-xs",
      bare: "text-sm",
    },
  },
  compoundVariants: [{ variant: "ghost", size: "default", className: "h-auto" }],
  defaultVariants: { variant: "default", size: "default" },
});

function Input({
  className,
  variant,
  size,
  ...props
}: Omit<ComponentProps<"input">, "size"> & VariantProps<typeof inputVariants>) {
  return <input data-slot="input" className={cn(inputVariants({ variant, size }), className)} {...props} />;
}

export { Input, inputVariants };
