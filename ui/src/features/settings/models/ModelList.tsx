import { useMutation, useQueryClient } from "@tanstack/react-query";
import { LoaderCircle, RefreshCw, Search, Unplug } from "lucide-react";
import { useState, type ReactNode } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { useModels, useProviders } from "@/app/queries/models";
import { useUpdateSettings } from "@/app/queries/settings";
import { ErrorMessage } from "@/components/error-message";
import { ProviderLogo } from "@/components/provider-logo";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Item, ItemGroup, ItemGroupLabel } from "@/components/ui/item";
import { commands, type Model, type Settings } from "@/ipc/api";
import { groupBy, toggled } from "@/lib/collections";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import { ModelRow } from "./ModelRow";

/** Rows a provider shows before "Show all". */
const FOLDED = 20;

/** Every model of every provider, grouped by provider, each one shown in the picker or not. */
export function ModelList({ settings }: { settings: Settings }) {
  const queryClient = useQueryClient();
  const models = useModels("all");
  const labelOf = useProviderLabel(settings);
  const update = useUpdateSettings();
  const [query, setQuery] = useState("");
  const [unfolded, setUnfolded] = useState<ReadonlySet<string>>(new Set());
  const refresh = useMutation({
    mutationFn: () =>
      commands.listModelsCommand({ all: true, refresh: true }).then((response) => response.models),
    onSuccess: (list) => {
      queryClient.setQueryData(keys.models("all"), list);
      void queryClient.invalidateQueries({ queryKey: keys.models("offered") });
    },
  });

  const hidden = new Set(settings.hiddenModels);
  const all = models.data ?? [];
  const search = query.trim().toLowerCase();
  const matches = all.filter((model) =>
    `${model.modelId} ${model.label} ${labelOf(model.provider)}`.toLowerCase().includes(search),
  );
  const groups = groupBy(matches, (model) => model.provider);
  const shown = all.filter((model) => !hidden.has(model.key)).length;

  return (
    <div className="flex flex-col gap-2">
      <div className="flex items-center justify-between gap-2">
        <h4 className="m-0 flex items-center gap-2 text-sm font-medium">
          {t("Models")}
          <span className="text-xs font-normal text-muted-foreground">
            {shown === all.length
              ? all.length
              : t("{shown} of {total} in the picker", { shown, total: all.length })}
          </span>
        </h4>
        <span className="flex items-center gap-1.5">
          <ModelSearch value={query} onChange={setQuery} />
          <Button
            variant="ghost"
            size="icon"
            aria-label={t("Refresh models")}
            title={t("Ask every provider again")}
            disabled={refresh.isPending}
            onClick={() => refresh.mutate()}
          >
            <RefreshCw size={ICON.sm} className={cn(refresh.isPending && "animate-spin")} />
          </Button>
        </span>
      </div>

      <ItemGroup aria-label={t("Models")}>
        {models.isPending && (
          <Note>
            <LoaderCircle size={ICON.sm} className="animate-spin" /> {t("Asking your providers…")}
          </Note>
        )}
        {models.data && all.length === 0 && (
          <Note>
            <Unplug size={ICON.sm} /> {t("No models yet. Add a provider above.")}
          </Note>
        )}
        {all.length > 0 && matches.length === 0 && <Note>{t("No model matches “{query}”.", { query })}</Note>}
        {[...groups].map(([provider, list]) => (
          <ProviderModels
            key={provider}
            logo={<ProviderLogo id={provider} />}
            label={labelOf(provider)}
            models={list}
            open={!!search || unfolded.has(provider)}
            onOpen={() => setUnfolded(new Set(unfolded).add(provider))}
            defaultModel={settings.defaultModel}
            hidden={hidden}
            onToggle={(key) => update.mutate({ hiddenModels: [...toggled(hidden, key)].sort() })}
          />
        ))}
      </ItemGroup>
      <ErrorMessage error={refresh.error ?? update.error} />
    </div>
  );
}

/** The models of a provider under its name; until `open`, only the first ones when there are many. */
function ProviderModels({
  logo,
  label,
  models,
  open,
  onOpen,
  defaultModel,
  hidden,
  onToggle,
}: {
  logo: ReactNode;
  label: string;
  models: Model[];
  open: boolean;
  onOpen: () => void;
  defaultModel: string | null;
  /** The keys of those the picker does not show. */
  hidden: ReadonlySet<string>;
  /** Shows the model in the picker, or hides it. */
  onToggle: (key: string) => void;
}) {
  const visible = open ? models : models.slice(0, FOLDED);
  return (
    <>
      <ItemGroupLabel>
        {logo}
        {label}
        <span className="font-normal">{models.length}</span>
      </ItemGroupLabel>
      {visible.map((model) => (
        <ModelRow
          key={model.key}
          model={model}
          isDefault={defaultModel === model.key}
          shown={!hidden.has(model.key)}
          onShow={() => onToggle(model.key)}
        />
      ))}
      {visible.length < models.length && (
        <Item className="p-0">
          <button
            type="button"
            onClick={onOpen}
            className="w-full px-4 py-1.5 text-left text-xs text-muted-foreground hover:bg-hover hover:text-foreground"
          >
            {t("Show all {count}", { count: models.length })}
          </button>
        </Item>
      )}
    </>
  );
}

/** The name of a provider, a local server or an endpoint, from the id its models carry. */
function useProviderLabel(settings: Settings) {
  const providers = useProviders();
  return (id: string) =>
    providers.data?.find((provider) => provider.id === id)?.label ??
    settings.localServers.find((server) => server.id === id)?.label ??
    settings.customEndpoints.find((endpoint) => `custom-${endpoint.id}` === id)?.name ??
    id;
}

function ModelSearch({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <span className="relative flex items-center">
      <Search size={ICON.xs} className="pointer-events-none absolute left-2.5 text-foreground-faint" />
      <Input
        size="sm"
        aria-label={t("Search models")}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={t("Search models")}
        className="w-56 pl-7"
      />
    </span>
  );
}

function Note({ children }: { children: ReactNode }) {
  return <Item className="py-3 text-sm text-muted-foreground">{children}</Item>;
}
