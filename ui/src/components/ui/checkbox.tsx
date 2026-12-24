import { Check } from "lucide-react";
import type { ComponentProps, ReactNode } from "react";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";

/** Drawn here: with a light `accent-color`, the platform's is white in the dark theme even when it is
 *  not checked. */
function Checkbox({
  className,
  onCheckedChange,
  ...props
}: Omit<ComponentProps<"input">, "type" | "onChange"> & { onCheckedChange: (checked: boolean) => void }) {
  return (
    <span data-slot="checkbox" className={cn("relative flex size-3.5 shrink-0", className)}>
      <input
        type="checkbox"
        onChange={(event) => onCheckedChange(event.target.checked)}
        className="peer m-0 size-full appearance-none rounded-sm border border-foreground-faint bg-background checked:border-primary checked:bg-primary disabled:opacity-50"
        {...props}
      />
      <Check
        size={ICON.xs}
        strokeWidth={3}
        aria-hidden
        className="pointer-events-none absolute inset-0 m-auto hidden text-primary-foreground peer-checked:block"
      />
    </span>
  );
}

/** A line of a list where several things can be chosen: the whole line checks it. */
function CheckboxItem({
  icon,
  label,
  hint,
  checked,
  disabled,
  onCheckedChange,
}: {
  icon?: ReactNode;
  label: string;
  hint?: ReactNode;
  checked: boolean;
  disabled?: boolean;
  onCheckedChange: (checked: boolean) => void;
}) {
  return (
    <label
      data-slot="checkbox-item"
      className="flex shrink-0 cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 hover:bg-hover has-disabled:cursor-default"
    >
      <Checkbox aria-label={label} checked={checked} disabled={disabled} onCheckedChange={onCheckedChange} />
      {icon && <span className="flex shrink-0 text-foreground-subtle">{icon}</span>}
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-sm">{label}</span>
        {hint && <span className="line-clamp-2 text-2xs text-muted-foreground">{hint}</span>}
      </span>
    </label>
  );
}

export { Checkbox, CheckboxItem };
