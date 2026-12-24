import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

const textareaVariants = cva("block w-full resize-none text-sm text-foreground disabled:opacity-50", {
  variants: {
    variant: {
      default: "rounded-md border border-input bg-muted px-2.5 py-2 focus-visible:border-input-focus",
      ghost: "bg-transparent",
    },
  },
  defaultVariants: { variant: "default" },
});

function Textarea({
  className,
  variant,
  ...props
}: ComponentProps<"textarea"> & VariantProps<typeof textareaVariants>) {
  return (
    <textarea data-slot="textarea" className={cn(textareaVariants({ variant }), className)} {...props} />
  );
}

export { Textarea };
