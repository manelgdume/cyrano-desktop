import { ChevronDown, Sparkles } from "lucide-react";
import { useEffect, useState } from "react";
import { useAppInfo, useUpdateSettings } from "@/app/queries/settings";
import { useModels } from "@/app/queries/models";
import { ErrorMessage } from "@/components/error-message";
import { type Effort, type Model, type Settings, type SettingsPatch, type Theme } from "@/ipc/api";
import { changeTo } from "@/ipc/change";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Item, ItemGroup } from "@/components/ui/item";
import { NativeSelect } from "@/components/ui/native-select";
import { Switch } from "@/components/ui/switch";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { modelLabel } from "@/features/agent/format";
import { ModelMenu } from "@/features/sessions/ModelMenu";
import { AgentModes } from "./AgentModes";
import { Row, SectionTitle } from "./controls";
import { t, msg } from "@/app/i18n";
import { ICON } from "@/lib/icons";

type SectionProps = { settings: Settings };

function useSave() {
  const update = useUpdateSettings();
  return {
    save: (patch: SettingsPatch) => update.mutate(patch),
    error: update.error,
  };
}

export function ProfileSection({ settings }: SectionProps) {
  const { save, error } = useSave();
  const [name, setName] = useState(settings.profileName ?? "");
  useEffect(() => setName(settings.profileName ?? ""), [settings.profileName]);
  const commitName = () => {
    if ((settings.profileName ?? "") !== name.trim()) save({ profileName: changeTo(name.trim() || null) });
  };
  const initial = (settings.profileName ?? "").trim().charAt(0).toUpperCase();

  return (
    <>
      <SectionTitle
        title={t("Profile")}
        description={t("Cyrano works without an account. This data stays on your machine.")}
      />
      <ItemGroup>
        <Item className="gap-3.5 p-4">
          <span className="flex size-12 items-center justify-center rounded-full border border-border-strong bg-accent text-lg font-semibold text-foreground-dim">
            {initial}
          </span>
          <div className="flex flex-1 flex-col gap-1.5">
            <label htmlFor="profile-name" className="text-sm text-foreground-subtle">
              {t("Name")}
            </label>
            <Input
              id="profile-name"
              value={name}
              maxLength={64}
              placeholder={t("Your name")}
              onChange={(event) => setName(event.target.value)}
              onBlur={commitName}
              onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
            />
          </div>
        </Item>
        <Row title={t("Theme")}>
          <ToggleGroup<Theme>
            aria-label={t("Theme")}
            value={settings.theme}
            onValueChange={(theme) => save({ theme })}
          >
            {[
              { value: "dark", label: t("Dark") },
              { value: "light", label: t("Light") },
              { value: "system", label: t("System") },
            ].map((option) => (
              <ToggleGroupItem key={option.value} value={option.value}>
                {option.label}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </Row>
        <Row title={t("Language")}>
          <NativeSelect
            aria-label={t("Language")}
            value={settings.language}
            onChange={(event) => save({ language: event.target.value })}
          >
            <option value="en">English</option>
            <option value="es">Español</option>
          </NativeSelect>
        </Row>
      </ItemGroup>
      <ErrorMessage error={error} />
    </>
  );
}

/** The same searchable menu as the prompt box, without the per-session options. */
function DefaultModelPicker({
  models,
  value,
  onPick,
}: {
  models: Model[];
  value: string | null;
  onPick: (key: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const label = modelLabel(value, models);
  const provider = models.find((model) => model.key === value)?.provider;
  return (
    <span className="relative">
      <Button
        variant="outline"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={t("Default model: {model}", { model: label })}
        onClick={() => setOpen(!open)}
        className="max-w-72 text-foreground-dim"
      >
        <Sparkles size={ICON.sm} className="shrink-0" />
        <span className="truncate">{label}</span>
        {provider && <span className="truncate text-muted-foreground">· {provider}</span>}
        <ChevronDown size={ICON.xs} className="shrink-0 text-muted-foreground" />
      </Button>
      <ModelMenu
        open={open}
        onClose={() => setOpen(false)}
        models={models}
        current={value}
        side="bottom"
        align="end"
        onPick={(key) => {
          setOpen(false);
          if (key !== value) onPick(key);
        }}
      />
    </span>
  );
}

const EFFORTS: { value: Effort; label: string }[] = [
  { value: "low", label: msg("Low") },
  { value: "medium", label: msg("Medium") },
  { value: "high", label: msg("High") },
  { value: "xhigh", label: msg("Extra") },
  { value: "max", label: msg("Max") },
];

export function AgentsSection({ settings }: SectionProps) {
  const { save, error } = useSave();
  const models = useModels();
  const max = settings.maxParallelAgents;
  return (
    <>
      <SectionTitle title={t("Agents")} description={t("Defaults every new agent starts with.")} />
      <ItemGroup>
        <Row title={t("Default model")} hint={t("From your active providers and local models")}>
          {models.data && models.data.length > 0 ? (
            <DefaultModelPicker
              models={models.data}
              value={settings.defaultModel}
              onPick={(defaultModel) => save({ defaultModel: changeTo(defaultModel) })}
            />
          ) : (
            <span className="text-muted-foreground">{t("Connect a provider first")}</span>
          )}
        </Row>
        <Row
          title={t("Reasoning effort")}
          hint={t("How hard models think before acting. Higher is slower and costs more.")}
        >
          <ToggleGroup<Effort>
            aria-label={t("Reasoning effort")}
            value={settings.effort}
            onValueChange={(effort) => save({ effort })}
          >
            {EFFORTS.map((option) => (
              <ToggleGroupItem key={option.value} value={option.value}>
                {t(option.label)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </Row>
        <Row title={t("Parallel agents")} hint={t("The rest wait in a queue")}>
          <div className="flex items-center rounded-md border border-input">
            <Button
              variant="ghost"
              size="icon-lg"
              aria-label={t("Fewer agents")}
              disabled={max <= 1}
              onClick={() => save({ maxParallelAgents: max - 1 })}
              className="rounded-r-none text-foreground-dim"
            >
              −
            </Button>
            <span aria-label={t("Parallel agents")} className="w-8 text-center font-mono">
              {max}
            </span>
            <Button
              variant="ghost"
              size="icon-lg"
              aria-label={t("More agents")}
              disabled={max >= 16}
              onClick={() => save({ maxParallelAgents: max + 1 })}
              className="rounded-l-none text-foreground-dim"
            >
              +
            </Button>
          </div>
        </Row>
        <Row
          title={t("One worktree per agent")}
          hint={t("Each agent works in its own copy of the repository")}
        >
          <Switch
            aria-label={t("One worktree per agent")}
            checked={settings.worktreePerAgent}
            onCheckedChange={(worktreePerAgent) => save({ worktreePerAgent })}
          />
        </Row>
      </ItemGroup>
      <ErrorMessage error={error} />
      <AgentModes settings={settings} />
    </>
  );
}

export function AboutSection() {
  const info = useAppInfo();
  return (
    <>
      <SectionTitle
        title={t("About")}
        description={t("Cyrano is open source. You can audit it, modify it and deploy it wherever you want.")}
      />
      <ItemGroup>
        <Row
          title={t("Version {version}", { version: info.data?.version ?? "…" })}
          hint={t("Updates are published as signed installers on the releases page")}
        />
        <Row title={t("License")} hint={info.data?.license ?? "MIT"} />
      </ItemGroup>
    </>
  );
}
