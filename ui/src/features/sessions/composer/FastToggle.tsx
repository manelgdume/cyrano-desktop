import { Zap } from "lucide-react";
import { t } from "@/app/i18n";
import { useProviders } from "@/app/queries/models";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import type { SessionOptions } from "./useSessionOptions";

/** Turns the fast mode on or off, for the models that have one. */
export function FastToggle({ options }: { options: SessionOptions }) {
  const { model, fast, pickFast } = options;
  const providers = useProviders();
  if (!model?.fast) return null;
  const speedHint = providers.data?.find((provider) => provider.id === model.provider)?.speedHint;
  return (
    <Button
      variant="ghost"
      aria-label={t("Fast mode")}
      aria-pressed={fast}
      title={`${t("Fast mode")}: ${speedHint ? t(speedHint) : t("2× price")}`}
      onClick={() => pickFast(!fast)}
      className={cn("h-7.5 px-2", fast && "text-foreground-dim")}
    >
      <Zap size={ICON.sm} className={cn("shrink-0", fast && "fill-current")} />
      {t("Fast")}
      {fast && <span className="text-muted-foreground">· {t("2× price")}</span>}
    </Button>
  );
}
