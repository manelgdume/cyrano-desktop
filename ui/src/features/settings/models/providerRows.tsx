import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Check, LoaderCircle, Server, X } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { refreshProviders } from "@/app/queries/models";
import { ErrorMessage } from "@/components/error-message";
import { ProviderLogo } from "@/components/provider-logo";
import { Button } from "@/components/ui/button";
import { Item } from "@/components/ui/item";
import { commands, type Provider } from "@/ipc/api";
import { ICON } from "@/lib/icons";

/** One configured provider on a line: what it is, how many models, and its actions. */
function ProviderRow({
  icon,
  name,
  detail,
  models,
  children,
  below,
}: {
  icon: ReactNode;
  name: string;
  detail: ReactNode;
  models: number;
  children?: ReactNode;
  below?: ReactNode;
}) {
  return (
    <Item className="flex-col items-stretch gap-0 px-0 py-0">
      <div className="flex items-center gap-3 px-4 py-2.5">
        <span className="flex size-7 shrink-0 items-center justify-center rounded-md bg-accent text-foreground-dim">
          {icon}
        </span>
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="truncate text-sm font-medium">{name}</span>
          <span className="truncate text-xs text-muted-foreground">{detail}</span>
        </span>
        <span className="shrink-0 text-xs text-muted-foreground">
          {models === 1 ? t("1 model") : t("{count} models", { count: models })}
        </span>
        <span className="flex shrink-0 items-center gap-1">{children}</span>
      </div>
      {below}
    </Item>
  );
}

/** A local server or an endpoint, found by its address. */
export function ServerRow({
  id,
  name,
  baseUrl,
  models,
  onRemove,
}: {
  /** That of a well-known server. */
  id?: string;
  name: string;
  baseUrl: string;
  models: number;
  onRemove: () => void;
}) {
  return (
    <ProviderRow
      icon={<ProviderLogo id={id ?? ""} size={ICON.md} fallback={<Server size={ICON.sm} />} />}
      name={name}
      detail={<span className="font-mono">{baseUrl}</span>}
      models={models}
    >
      <Button variant="ghost" size="xs" onClick={onRemove} aria-label={t("Remove {name}", { name })}>
        {t("Remove")}
      </Button>
    </ProviderRow>
  );
}

/** A provider whose key is in the keychain: test it or remove it. */
export function KeyRow({ provider, models }: { provider: Provider; models: number }) {
  const queryClient = useQueryClient();
  const remove = useMutation({
    mutationFn: () => commands.deleteProviderKeyCommand({ providerId: provider.id }),
    onSuccess: () => refreshProviders(queryClient),
  });
  const test = useMutation({
    mutationFn: () => commands.testProviderCommand({ providerId: provider.id }),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: keys.allModels }),
  });
  return (
    <ProviderRow
      icon={
        <ProviderLogo
          id={provider.id}
          size={ICON.md}
          fallback={<span className="text-xs font-semibold">{provider.label.charAt(0).toUpperCase()}</span>}
        />
      }
      name={provider.label}
      detail={t("API key in your system keychain")}
      models={models}
      below={<ErrorMessage error={test.error ?? remove.error} className="px-4 pb-2.5 pl-14 text-xs" />}
    >
      <Button variant="ghost" size="xs" disabled={test.isPending} onClick={() => test.mutate()}>
        <TestResult status={test.status} />
        {t("Test")}
      </Button>
      <Button
        variant="ghost"
        size="xs"
        disabled={remove.isPending}
        onClick={() => remove.mutate()}
        className="hover:text-status-stopped"
      >
        {t("Remove")}
      </Button>
    </ProviderRow>
  );
}

/** How testing a key is going, or went. */
function TestResult({ status }: { status: "idle" | "pending" | "success" | "error" }) {
  switch (status) {
    case "pending":
      return <LoaderCircle size={ICON.xs} className="animate-spin" />;
    case "success":
      return <Check size={ICON.xs} aria-label={t("Works")} className="text-status-done" />;
    case "error":
      return <X size={ICON.xs} aria-label={t("Failed")} className="text-status-stopped" />;
    case "idle":
      return null;
  }
}
