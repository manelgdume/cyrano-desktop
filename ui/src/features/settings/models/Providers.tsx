import { useMutation, useQueryClient } from "@tanstack/react-query";
import { LoaderCircle, Radar } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { useModels, useProviders } from "@/app/queries/models";
import { storeSettings, useUpdateSettings } from "@/app/queries/settings";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Item, ItemGroup } from "@/components/ui/item";
import { commands, type Provider, type ServerProbe, type Settings } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { AddEndpoint, AddKey } from "./addProvider";
import { AddProviderMenu } from "./AddProviderMenu";
import { KeyRow, ServerRow } from "./providerRows";

type Adding = { kind: "key"; provider: Provider } | { kind: "endpoint" };

/** The providers set up: API keys, local servers and endpoints, and the menu that adds one. */
export function Providers({ settings }: { settings: Settings }) {
  const providers = useProviders();
  const [adding, setAdding] = useState<Adding | null>(null);
  const { scan, countModels } = useModelCounts();
  const { turnOnServer, turnOffServer, removeEndpoint, error } = useServers(settings);

  const cloud = (providers.data ?? []).filter((provider) => provider.needsKey && !provider.local);
  const connected = cloud.filter((provider) => provider.hasKey);
  const servers = settings.localServers.filter((server) => server.enabled);
  const total = connected.length + servers.length + settings.customEndpoints.length;

  return (
    <div className="flex flex-col gap-2">
      <div className="flex items-center justify-between gap-2">
        <h4 className="m-0 flex items-center gap-2 text-sm font-medium">
          {t("Providers")} <span className="text-xs font-normal text-muted-foreground">{total}</span>
        </h4>
        <span className="flex items-center gap-1.5">
          {servers.length > 0 && (
            <Button variant="ghost" size="xs" disabled={scan.isPending} onClick={() => scan.mutate()}>
              {scan.isPending ? (
                <LoaderCircle size={ICON.xs} className="animate-spin" />
              ) : (
                <Radar size={ICON.xs} />
              )}
              {scan.isPending ? t("Scanning…") : t("Scan local servers")}
            </Button>
          )}
          <AddProviderMenu
            withoutKey={cloud.filter((provider) => !provider.hasKey)}
            serversOff={settings.localServers.filter((server) => !server.enabled)}
            onKey={(provider) => setAdding({ kind: "key", provider })}
            onServer={turnOnServer}
            onEndpoint={() => setAdding({ kind: "endpoint" })}
          />
        </span>
      </div>

      <Collapse open={!!adding}>
        {adding?.kind === "key" && (
          <AddKey key={adding.provider.id} provider={adding.provider} onDone={() => setAdding(null)} />
        )}
        {adding?.kind === "endpoint" && <AddEndpoint onDone={() => setAdding(null)} />}
      </Collapse>

      <ItemGroup aria-label={t("Providers")}>
        {connected.map((provider) => (
          <KeyRow key={provider.id} provider={provider} models={countModels(provider.id)} />
        ))}
        {servers.map(({ id, label, baseUrl }) => (
          <ServerRow
            key={id}
            id={id}
            name={label}
            baseUrl={baseUrl}
            models={countModels(id)}
            onRemove={() => turnOffServer(id)}
          />
        ))}
        {settings.customEndpoints.map(({ id, name, baseUrl }) => (
          <ServerRow
            key={id}
            name={name}
            baseUrl={baseUrl}
            models={countModels(`custom-${id}`)}
            onRemove={() => removeEndpoint(id)}
          />
        ))}
        {total === 0 && (
          <Item className="py-3 text-sm text-muted-foreground">
            {t("No provider yet. Add an API key, or a model server running on your machine.")}
          </Item>
        )}
      </ItemGroup>

      <ErrorMessage error={providers.error ?? scan.error ?? error} />
      {connected.some((provider) => provider.kind === "anthropic") && (
        <p className="m-0 text-xs text-muted-foreground">
          {t(
            "With Claude models on Anthropic, Cyrano turns on server-side refusal fallbacks: if a request is declined, the API retries it on a fallback model by itself.",
          )}
        </p>
      )}
    </div>
  );
}

/** How many models a provider has: for a local server, those it said when it was last scanned. */
function useModelCounts() {
  const queryClient = useQueryClient();
  const models = useModels("all");
  // Not the mutation's own data, which is gone while it scans again.
  const [scanned, setScanned] = useState<ServerProbe[]>([]);
  const scan = useMutation({
    mutationFn: () => commands.scanLocalServersCommand().then((response) => response.servers),
    onSuccess: (servers) => {
      setScanned(servers);
      void queryClient.invalidateQueries({ queryKey: keys.allModels });
    },
  });
  const countModels = (providerId: string) => {
    const server = scanned.find((probe) => probe.id === providerId);
    if (server?.reachable) return server.models.length;
    return (models.data ?? []).filter((model) => model.provider === providerId).length;
  };
  return { scan, countModels };
}

/** Turning local servers on and off, and removing endpoints. */
function useServers(settings: Settings) {
  const queryClient = useQueryClient();
  const update = useUpdateSettings();
  const remove = useMutation({
    mutationFn: (endpointId: string) =>
      commands.deleteCustomEndpointCommand({ endpointId }).then((response) => response.settings),
    onSuccess: (saved) => void storeSettings(queryClient, saved),
  });
  const updateServer = (id: string, change: { enabled: boolean }) =>
    update.mutate({
      localServers: settings.localServers.map((server) =>
        server.id === id ? { ...server, ...change } : server,
      ),
    });
  return {
    error: remove.error ?? update.error,
    turnOnServer: (id: string) => updateServer(id, { enabled: true }),
    turnOffServer: (id: string) => updateServer(id, { enabled: false }),
    removeEndpoint: (id: string) => remove.mutate(id),
  };
}
