import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogTitle } from "@/components/ui/dialog";
import { ICON } from "@/lib/icons";

/** Nothing closes the dialog while its action is under way. */
const stayOpen = () => {};

/** Asks before something that can't be undone: what happens (`children`), Cancel and the action. */
export function ConfirmDialog({
  label,
  title,
  icon: Icon,
  action,
  pending = false,
  disabled = false,
  error,
  onCancel,
  onConfirm,
  children,
}: {
  /** Accessible name of the dialog. */
  label: string;
  title: string;
  icon: LucideIcon;
  /** What the confirming button says. */
  action: string;
  /** The action is under way: it can't be cancelled or asked for again. */
  pending?: boolean;
  /** The action can't be done yet. */
  disabled?: boolean;
  /** Why the action failed. */
  error?: unknown;
  onCancel: () => void;
  onConfirm: () => void;
  children: ReactNode;
}) {
  return (
    <Dialog label={label} onClose={pending ? stayOpen : onCancel} size="sm" offset="low">
      <DialogBody>
        <div className="flex items-center gap-2.5">
          <span className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-status-stopped/12 text-status-stopped">
            <Icon size={ICON.sm} />
          </span>
          <DialogTitle>{title}</DialogTitle>
        </div>
        {children}
        <ErrorMessage error={error} className="text-xs" />
      </DialogBody>
      <DialogFooter>
        <Button variant="outline" disabled={pending} onClick={onCancel} className="text-foreground">
          {t("Cancel")}
        </Button>
        <Button variant="destructive" disabled={pending || disabled} onClick={onConfirm}>
          {action}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
