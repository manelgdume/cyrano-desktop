import { createContext, useContext, useId, type ComponentProps } from "react";
import { cn } from "@/lib/utils";
import { glide, motion } from "@/lib/motion";

interface ToggleGroupState {
  value: string;
  onValueChange: (value: string) => void;
  pill: string;
  fill: boolean;
}

const ToggleGroupContext = createContext<ToggleGroupState | null>(null);

/** A single-choice segmented control; the selected item's background glides between items. */
function ToggleGroup<T extends string>({
  value,
  onValueChange,
  fill = false,
  className,
  children,
  ...props
}: Omit<ComponentProps<"div">, "onChange"> & {
  value: T;
  onValueChange: (value: T) => void;
  /** Stretch to the container, the items sharing the width. */
  fill?: boolean;
}) {
  const pill = useId();
  return (
    <ToggleGroupContext.Provider
      value={{ value, onValueChange: onValueChange as (value: string) => void, pill, fill }}
    >
      <div
        data-slot="toggle-group"
        role="group"
        className={cn("flex rounded-md border border-input bg-muted p-0.5", fill && "w-full", className)}
        {...props}
      >
        {children}
      </div>
    </ToggleGroupContext.Provider>
  );
}

function ToggleGroupItem({
  value,
  className,
  children,
  ...props
}: ComponentProps<"button"> & { value: string }) {
  const group = useContext(ToggleGroupContext);
  if (!group) throw new Error("ToggleGroupItem must be inside a ToggleGroup");
  const pressed = group.value === value;
  return (
    <button
      data-slot="toggle-group-item"
      type="button"
      aria-pressed={pressed}
      data-state={pressed ? "on" : "off"}
      onClick={() => group.onValueChange(value)}
      className={cn(
        "relative h-6.5 rounded-sm px-2.5 text-xs",
        group.fill && "min-w-0 flex-1 px-0",
        pressed ? "text-foreground" : "text-foreground-subtle",
        className,
      )}
      {...props}
    >
      {pressed && (
        <motion.span
          layoutId={group.pill}
          transition={glide}
          className="absolute inset-0 rounded-sm bg-accent"
        />
      )}
      <span className="relative">{children}</span>
    </button>
  );
}

export { ToggleGroup, ToggleGroupItem };
