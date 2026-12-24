import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { keys } from "@/app/queries/keys";
import { refreshProviders } from "@/app/queries/models";
import { storeSettings } from "@/app/queries/settings";
import { commands, type Provider } from "@/ipc/api";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { t } from "@/app/i18n";

/** The key of a provider not connected yet. It goes to the keychain and is never shown again. */
export function AddKey({ provider, onDone }: { provider: Provider; onDone: () => void }) {
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState("");
  const save = useMutation({
    mutationFn: () => commands.saveProviderKeyCommand({ providerId: provider.id, key: draft.trim() }),
    onSuccess: () => {
      refreshProviders(queryClient);
      onDone();
    },
  });
  return (
    <Card className="mb-2 flex flex-col gap-2 bg-panel px-4 py-3">
      <span className="text-sm">
        <span className="font-medium">{provider.label}</span>
        {provider.hint && <span className="text-muted-foreground"> · {t(provider.hint)}</span>}
      </span>
      <form
        className="flex gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (draft.trim()) save.mutate();
        }}
      >
        <Input
          type="password"
          size="sm"
          autoFocus
          aria-label={t("{label} API key", { label: provider.label })}
          autoComplete="off"
          spellCheck={false}
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          placeholder={provider.keyPlaceholder ?? t("API key")}
          className="flex-1 font-mono"
        />
        <Button variant="ghost" size="sm" onClick={onDone}>
          {t("Cancel")}
        </Button>
        <Button type="submit" size="sm" disabled={!draft.trim() || save.isPending}>
          {t("Save")}
        </Button>
      </form>
      <ErrorMessage error={save.error} className="text-xs" />
    </Card>
  );
}

/** A server with `/v1/chat/completions`: vLLM, llama.cpp, LocalAI… */
export function AddEndpoint({ onDone }: { onDone: () => void }) {
  const queryClient = useQueryClient();
  const [name, setName] = useState("");
  const [url, setUrl] = useState("");
  const [apiKey, setApiKey] = useState("");
  const add = useMutation({
    mutationFn: () =>
      commands
        .createCustomEndpointCommand({
          name: name.trim(),
          baseUrl: url.trim(),
          apiKey: apiKey.trim() || null,
        })
        .then((response) => response.settings),
    onSuccess: (saved) => {
      void storeSettings(queryClient, saved);
      void queryClient.invalidateQueries({ queryKey: keys.providers });
      onDone();
    },
  });
  return (
    <Card className="mb-2 flex flex-col gap-2 bg-panel px-4 py-3">
      <span className="text-sm">
        <span className="font-medium">{t("OpenAI-compatible endpoint")}</span>
        <span className="text-muted-foreground">
          {" "}
          {t("· vLLM, llama.cpp server, LocalAI or any server with /v1/chat/completions")}
        </span>
      </span>
      <form
        className="flex flex-wrap gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          add.mutate();
        }}
      >
        <Input
          size="sm"
          autoFocus
          aria-label={t("Endpoint name")}
          required
          value={name}
          onChange={(event) => setName(event.target.value)}
          placeholder={t("Name")}
          className="w-32"
        />
        <Input
          size="sm"
          aria-label={t("Endpoint URL")}
          required
          value={url}
          onChange={(event) => setUrl(event.target.value)}
          placeholder="http://localhost:8000/v1"
          className="min-w-48 flex-1 font-mono"
        />
        <Input
          size="sm"
          aria-label={t("Endpoint API key")}
          type="password"
          autoComplete="off"
          value={apiKey}
          onChange={(event) => setApiKey(event.target.value)}
          placeholder={t("API key (optional)")}
          className="w-40"
        />
        <Button variant="ghost" size="sm" onClick={onDone}>
          {t("Cancel")}
        </Button>
        <Button type="submit" size="sm" disabled={add.isPending}>
          {t("Add")}
        </Button>
      </form>
      <ErrorMessage error={add.error} className="text-xs" />
    </Card>
  );
}
