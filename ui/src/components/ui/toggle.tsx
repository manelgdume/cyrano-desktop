import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

/** A button that stays pressed: one of several things that can be chosen together. */
function Toggle({
  pressed,
  onPressedChange,
  className,
  ...props
}: Omit<ComponentProps<"button">, "onClick"> & {
  pressed: boolean;
  onPressedChange: (pressed: boolean) => void;
}) {
  return (
    <button
      data-slot="toggle"
      type="button"
      aria-pressed={pressed}
      onClick={() => onPressedChange(!pressed)}
      className={cn(
        "h-7 rounded-md border px-2.5 text-xs",
        pressed
          ? "border-border-strong bg-accent text-foreground"
          : "border-input text-foreground-subtle hover:text-foreground",
        className,
      )}
      {...props}
    />
  );
}

export { Toggle };
