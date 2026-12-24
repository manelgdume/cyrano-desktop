import { FileText, Film, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { formatBytes } from "@/lib/format";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import { t } from "@/app/i18n";
import type { FileKind } from "@/lib/attachments";

/** A document or video: icon, name and size. With `onRemove`, a button to take it out. */
export function FileChip({
  name,
  kind,
  size,
  note,
  invalid,
  onRemove,
}: {
  name: string;
  kind: FileKind;
  size: number;
  /** Shown after the size. */
  note?: string;
  /** The model does not take it. */
  invalid?: boolean;
  onRemove?: () => void;
}) {
  const Icon = kind === "video" ? Film : FileText;
  return (
    <div
      title={name}
      className={cn(
        "flex h-14 max-w-60 items-center gap-2.5 rounded-lg border border-border bg-card px-3",
        invalid && "border-status-stopped",
      )}
    >
      <Icon size={ICON.lg} className="shrink-0 text-muted-foreground" />
      <span className="flex min-w-0 flex-col">
        <span className="truncate text-sm text-foreground">{name}</span>
        <span className="truncate text-xs text-muted-foreground">
          {formatBytes(size)}
          {note && ` · ${note}`}
        </span>
      </span>
      {onRemove && <RemoveFile name={name} onRemove={onRemove} className="-mr-1" />}
    </div>
  );
}

/** A picture in the input, with a button to take it out. */
export function ImageChip({
  name,
  src,
  invalid,
  onRemove,
}: {
  name: string;
  src: string;
  invalid?: boolean;
  onRemove: () => void;
}) {
  return (
    <div title={name} className="group/image relative size-14">
      <img
        src={src}
        alt={name}
        className={cn(
          "size-full rounded-lg border border-border object-cover",
          invalid && "border-status-stopped",
        )}
      />
      <RemoveFile
        name={name}
        onRemove={onRemove}
        className="absolute -top-1.5 -right-1.5 rounded-full border border-border bg-card shadow-sm"
      />
    </div>
  );
}

function RemoveFile({
  name,
  onRemove,
  className,
}: {
  name: string;
  onRemove: () => void;
  className?: string;
}) {
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-label={t("Remove {name}", { name })}
      title={t("Remove {name}", { name })}
      onClick={onRemove}
      className={cn("size-5 shrink-0", className)}
    >
      <X size={ICON.xs} />
    </Button>
  );
}
