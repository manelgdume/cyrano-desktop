import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { errorMessage } from "@/ipc/api";

/** The end of a form: why it failed, if it did, and the buttons. */
export function FormActions({
  action,
  busy,
  disabled = false,
  error,
  onCancel,
}: {
  /** What the button that sends it says. */
  action: string;
  busy: boolean;
  /** There is something to choose first. */
  disabled?: boolean;
  error: unknown;
  onCancel: () => void;
}) {
  return (
    <div className="flex items-center gap-2">
      {error != null && (
        <span role="alert" className="text-xs text-status-stopped">
          {errorMessage(error)}
        </span>
      )}
      <span className="flex-1" />
      <Button variant="ghost" onClick={onCancel} className="text-base text-foreground-subtle">
        {t("Cancel")}
      </Button>
      <Button type="submit" disabled={busy || disabled} className="px-3.5 text-base">
        {action}
      </Button>
    </div>
  );
}
