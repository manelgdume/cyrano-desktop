import { ChevronDown, KeyRound, Plus, Server } from "lucide-react";
import { t } from "@/app/i18n";
import { ProviderLogo } from "@/components/provider-logo";
import {
  DropdownMenuButton,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
} from "@/components/ui/dropdown-menu";
import type { Provider, Settings } from "@/ipc/api";
import { ICON } from "@/lib/icons";

/** "Add provider": those without a key yet, the local servers that are off, or any other server. */
export function AddProviderMenu({
  withoutKey,
  serversOff,
  onKey,
  onServer,
  onEndpoint,
}: {
  withoutKey: Provider[];
  serversOff: Settings["localServers"];
  onKey: (provider: Provider) => void;
  onServer: (id: string) => void;
  onEndpoint: () => void;
}) {
  return (
    <DropdownMenuButton
      label={t("Add provider")}
      variant="outline"
      className="w-72"
      trigger={
        <>
          <Plus size={ICON.xs} /> {t("Add provider")} <ChevronDown size={ICON.xs} />
        </>
      }
    >
      {(close) => (
        <>
          {withoutKey.length > 0 && <DropdownMenuLabel>{t("API key")}</DropdownMenuLabel>}
          {withoutKey.map((provider) => (
            <DropdownMenuItem
              key={provider.id}
              icon={<ProviderLogo id={provider.id} fallback={<KeyRound size={ICON.sm} />} />}
              onSelect={() => {
                onKey(provider);
                close();
              }}
            >
              {provider.label}
            </DropdownMenuItem>
          ))}
          {serversOff.length > 0 && (
            <>
              <DropdownMenuSeparator />
              <DropdownMenuLabel>{t("Local server")}</DropdownMenuLabel>
            </>
          )}
          {serversOff.map((server) => (
            <DropdownMenuItem
              key={server.id}
              icon={<ProviderLogo id={server.id} fallback={<Server size={ICON.sm} />} />}
              onSelect={() => {
                onServer(server.id);
                close();
              }}
            >
              {server.label}
            </DropdownMenuItem>
          ))}
          <DropdownMenuSeparator />
          <DropdownMenuItem
            icon={<Server size={ICON.sm} />}
            onSelect={() => {
              onEndpoint();
              close();
            }}
          >
            {t("OpenAI-compatible endpoint")}
          </DropdownMenuItem>
        </>
      )}
    </DropdownMenuButton>
  );
}
