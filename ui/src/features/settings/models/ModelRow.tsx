import { t } from "@/app/i18n";
import { Badge } from "@/components/ui/badge";
import { Item } from "@/components/ui/item";
import { Switch } from "@/components/ui/switch";
import { ModelLogo } from "@/features/sessions/ModelLogo";
import type { Model } from "@/ipc/api";
import { formatTokens } from "@/lib/format";
import { hasManyFamilies } from "@/lib/logos";
import { cn } from "@/lib/utils";

/** A model on a line: what it takes, and whether the picker shows it. */
export function ModelRow({
  model,
  isDefault,
  shown,
  onShow,
}: {
  model: Model;
  isDefault: boolean;
  shown: boolean;
  onShow: (show: boolean) => void;
}) {
  return (
    <Item className="gap-3 px-4 py-1.5">
      <span className={cn("flex min-w-0 flex-1 items-center gap-2", !shown && "opacity-50")}>
        {hasManyFamilies(model.provider) && <ModelLogo model={model} />}
        <span className="truncate text-foreground" title={model.label}>
          {model.label}
        </span>
        {isDefault && <Badge>{t("Default")}</Badge>}
      </span>
      <span className="flex shrink-0 items-center gap-1.5 text-xs text-foreground-faint">
        {model.efforts.length > 0 && <span title={t("Takes a reasoning effort")}>{t("Reasoning")}</span>}
        {model.fast && <span title={t("Has a faster, pricier tier")}>{t("· Fast")}</span>}
      </span>
      <span
        className="w-12 shrink-0 text-right font-mono text-xs text-muted-foreground"
        title={t("Context window, in tokens")}
      >
        {model.contextWindow > 0 ? formatTokens(model.contextWindow) : "—"}
      </span>
      <Switch
        aria-label={t("Show {model} in the model picker", { model: model.label })}
        title={t("Show in the model picker")}
        checked={shown}
        onCheckedChange={onShow}
      />
    </Item>
  );
}
