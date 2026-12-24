import { t } from "@/app/i18n";
import { useModels } from "@/app/queries/models";
import { ProviderLogo } from "@/components/provider-logo";
import { Item, ItemGroup, ItemTitle } from "@/components/ui/item";
import type { ProviderUsage, UsageTotal } from "@/ipc/api";
import { formatTokens } from "@/lib/format";
import { costLabel, missingLabel } from "./cost";

/** Each provider with its models. The bars compare what the providers cost. */
export function UsageByProvider({ providers }: { providers: ProviderUsage[] }) {
  const highest = Math.max(...providers.map((provider) => provider.total.dollars));
  const nameOf = useModelName();
  return (
    <div className="mt-2 flex flex-col gap-2">
      <h4 className="m-0 text-sm font-medium">{t("By provider")}</h4>
      <ItemGroup aria-label={t("By provider")}>
        {providers.map((provider) => (
          <Item key={provider.id} className="flex-col items-stretch gap-2">
            <div className="flex items-baseline justify-between gap-3">
              <ItemTitle className="flex min-w-0 items-center gap-2">
                <ProviderLogo id={provider.id} />
                <span className="truncate">{provider.label}</span>
              </ItemTitle>
              <span className="shrink-0 font-medium tabular-nums">{costLabel(provider.total)}</span>
            </div>
            {provider.total.dollars > 0 && <Bar share={provider.total.dollars / highest} />}
            {provider.models.map((model) => (
              <ModelLine key={model.modelId} name={nameOf(provider.id, model.modelId)} total={model.total} />
            ))}
          </Item>
        ))}
      </ItemGroup>
    </div>
  );
}

/** The name of a model that was used. One its provider no longer offers only has its id left. */
function useModelName() {
  const models = useModels("all");
  return (provider: string, modelId: string) =>
    models.data?.find((model) => model.provider === provider && model.modelId === modelId)?.label ?? modelId;
}

/** Its number is beside it, so a screen reader skips it. */
function Bar({ share }: { share: number }) {
  return (
    <div aria-hidden className="h-1.5 overflow-hidden rounded-sm bg-muted">
      <div className="h-full rounded-sm bg-info" style={{ width: `${share * 100}%` }} />
    </div>
  );
}

function ModelLine({ name, total }: { name: string; total: UsageTotal }) {
  const missing = missingLabel(total);
  return (
    <div className="flex items-baseline gap-3 text-xs text-muted-foreground">
      <span className="min-w-0 flex-1 truncate" title={name}>
        {name}
      </span>
      <span className="shrink-0">
        {missing && `${missing} · `}
        {t("{count} tokens", { count: formatTokens(total.promptTokens + total.outputTokens) })}
      </span>
      <span className="w-20 shrink-0 text-right text-foreground-dim tabular-nums">{costLabel(total)}</span>
    </div>
  );
}
