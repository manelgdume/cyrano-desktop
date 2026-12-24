import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";
import { glide, motion } from "@/lib/motion";

function Switch({
  checked,
  onCheckedChange,
  className,
  ...props
}: Omit<ComponentProps<"button">, "onChange"> & {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
}) {
  return (
    <button
      data-slot="switch"
      type="button"
      role="switch"
      aria-checked={checked}
      data-state={checked ? "checked" : "unchecked"}
      onClick={() => onCheckedChange(!checked)}
      className={cn(
        "flex h-4 w-7 shrink-0 rounded-lg p-0.5 disabled:opacity-50",
        checked ? "justify-end bg-primary" : "justify-start bg-foreground-faint",
        className,
      )}
      {...props}
    >
      <motion.span
        data-slot="switch-thumb"
        layout
        transition={glide}
        className="size-3 rounded-md bg-primary-foreground"
      />
    </button>
  );
}

export { Switch };
