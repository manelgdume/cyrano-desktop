import { useState } from "react";
import { language, t } from "@/app/i18n";
import { useUsage } from "@/app/queries/usage";
import { ErrorMessage } from "@/components/error-message";
import { Card, CardContent } from "@/components/ui/card";
import { Item, ItemDescription, ItemGroup } from "@/components/ui/item";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { Usage, UsagePeriod, UsageTotal } from "@/ipc/api";
import { formatTokens } from "@/lib/format";
import { SectionTitle } from "../controls";
import { costLabel, missingLabel } from "./cost";
import { UsageByProvider } from "./UsageByProvider";
import { UsageBySession } from "./UsageBySession";

/** What the agents spend on models, by provider and by session. */
export function UsageSection() {
  const [period, setPeriod] = useState<UsagePeriod>("month");
  const usage = useUsage(period);
  return (
    <>
      <SectionTitle
        title={t("Usage")}
        description={t(
          "What your agents spend on models. It is an estimate: your provider's invoice decides.",
        )}
      />
      <ToggleGroup<UsagePeriod>
        aria-label={t("Period")}
        value={period}
        onValueChange={setPeriod}
        className="self-start"
      >
        <ToggleGroupItem value="week">{t("{count} days", { count: 7 })}</ToggleGroupItem>
        <ToggleGroupItem value="month">{t("{count} days", { count: 30 })}</ToggleGroupItem>
        <ToggleGroupItem value="all">{t("Everything")}</ToggleGroupItem>
      </ToggleGroup>
      <ErrorMessage error={usage.error} />
      {usage.data && <UsageReport usage={usage.data} />}
      <p className="m-0 text-xs text-muted-foreground">
        {t(
          "The cost comes from the provider when it says it, and otherwise from the prices on models.dev on the day of the call. Taxes, discounts and free tiers are not included.",
        )}
      </p>
    </>
  );
}

function UsageReport({ usage }: { usage: Usage }) {
  if (usage.total.calls === 0) {
    return (
      <ItemGroup>
        <Item className="py-3">
          <ItemDescription>{t("No agent has used a model in this period.")}</ItemDescription>
        </Item>
      </ItemGroup>
    );
  }
  return (
    <>
      <Total total={usage.total} />
      <UsageByProvider providers={usage.providers} />
      <UsageBySession sessions={usage.sessions} />
    </>
  );
}

function Total({ total }: { total: UsageTotal }) {
  const missing = missingLabel(total);
  return (
    <Card role="group" aria-label={t("Total")}>
      <CardContent className="flex flex-col gap-1">
        <span className="text-title font-semibold">{costLabel(total)}</span>
        <span className="text-sm text-muted-foreground">
          {t("{calls} calls · {read} tokens read, {cached} from the cache · {written} written", {
            calls: total.calls.toLocaleString(language()),
            read: formatTokens(total.promptTokens),
            cached: formatTokens(total.cachedTokens),
            written: formatTokens(total.outputTokens),
          })}
        </span>
        {missing && (
          <span className="text-sm text-muted-foreground">
            {t("Not in the total: {calls}", { calls: missing })}
          </span>
        )}
      </CardContent>
    </Card>
  );
}
