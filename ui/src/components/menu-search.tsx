import { Search } from "lucide-react";
import type { KeyboardEvent } from "react";
import { Input } from "@/components/ui/input";
import { ICON } from "@/lib/icons";

/** The search box on top of a menu; the arrow keys pressed in it move through the list below. */
export function MenuSearch({
  label,
  value,
  onChange,
  onKeyDown,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  onKeyDown: (event: KeyboardEvent) => void;
}) {
  return (
    <div className="flex h-8 shrink-0 items-center gap-2 rounded-md bg-accent px-2">
      <Search size={ICON.sm} className="shrink-0 text-muted-foreground" />
      <Input
        variant="ghost"
        autoFocus
        value={value}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={onKeyDown}
        placeholder={label}
        aria-label={label}
        className="placeholder:text-muted-foreground"
      />
    </div>
  );
}
