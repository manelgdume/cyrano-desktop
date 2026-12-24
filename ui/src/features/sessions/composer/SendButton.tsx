import { ArrowUp } from "lucide-react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";

export function SendButton({
  disabled,
  noModels,
  onSend,
}: {
  disabled: boolean;
  /** No provider is connected, so nothing can be sent. */
  noModels: boolean;
  onSend: () => void;
}) {
  return (
    <Button
      size="icon-lg"
      aria-label={t("Send")}
      disabled={disabled || noModels}
      title={noModels ? t("Connect a provider in Settings › Models") : t("Send (Enter)")}
      onClick={onSend}
      className="ml-1 rounded-lg disabled:bg-accent disabled:text-foreground-faint disabled:opacity-100"
    >
      <ArrowUp size={ICON.md} />
    </Button>
  );
}
