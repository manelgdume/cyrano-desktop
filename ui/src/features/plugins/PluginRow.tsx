import { Pencil, RefreshCw, RotateCcw, Trash2, type LucideIcon } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import type { Plugin, PluginSpec } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { EditSkillForm } from "./EditSkillForm";
import { describeHook } from "./hookTools";
import { PluginLogo } from "./PluginLogo";
import type { PluginActions } from "./usePlugins";

/** An installed plugin: how it is, turning it on or off, and removing it. */
export function PluginRow({
  plugin,
  plugins,
  actions,
}: {
  plugin: Plugin;
  /** All of them: a hook can be for the tools of another. */
  plugins: Plugin[];
  actions: PluginActions;
}) {
  const { id, name, enabled, spec } = plugin;
  const [editing, setEditing] = useState(false);
  return (
    <div role="listitem" className="flex flex-col">
      <div className="flex items-center gap-3 px-4 py-3">
        <PluginLogo name={name} source={plugin.source} />
        <PluginText plugin={plugin} plugins={plugins} />
        {spec.kind === "mcp" && enabled && (
          <RowButton
            icon={RotateCcw}
            title={t("Restart")}
            label={t("Restart {name}", { name })}
            onClick={() => actions.restart(id)}
          />
        )}
        {spec.kind === "skill" && plugin.source?.includes("#") && (
          <RowButton
            icon={RefreshCw}
            title={t("Get its last version")}
            label={t("Update {name}", { name })}
            disabled={actions.busy}
            onClick={() => void actions.updateSkill(plugin)}
          />
        )}
        {spec.kind === "skill" && (
          <RowButton
            icon={Pencil}
            title={t("See or change what it says")}
            label={t("Edit {name}", { name })}
            onClick={() => setEditing(!editing)}
          />
        )}
        <RowButton
          icon={Trash2}
          title={t("Remove")}
          label={t("Remove {name}", { name })}
          onClick={() => void actions.remove(plugin)}
          className="hover:text-status-stopped"
        />
        <Switch
          aria-label={t("{name} enabled", { name })}
          checked={enabled}
          onCheckedChange={(checked) => actions.toggle(id, checked)}
        />
      </div>
      {spec.kind === "skill" && (
        <Collapse open={editing}>
          <EditSkillForm skill={plugin} spec={spec} onDone={() => setEditing(false)} />
        </Collapse>
      )}
    </div>
  );
}

function PluginText({ plugin, plugins }: { plugin: Plugin; plugins: Plugin[] }) {
  const { spec } = plugin;
  const status = describeStatus(plugin);
  const detail = plugin.server?.error ?? plugin.description;
  return (
    <div className="min-w-0 flex-1">
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-medium">{plugin.name}</span>
        <span className={cn("text-xs", status.tone)}>{status.text}</span>
      </div>
      <div className="truncate text-sm text-muted-foreground" title={detail}>
        {detail}
      </div>
      {spec.kind === "hook" && <Note title={spec.command}>{describeHook(spec, plugins)}</Note>}
      {spec.kind === "skill" && <Note title={plugin.source ?? undefined}>{describeSkill(spec)}</Note>}
    </div>
  );
}

function Note({ title, children }: { title?: string; children: string }) {
  return (
    <div className="truncate text-2xs text-muted-foreground" title={title}>
      {children}
    </div>
  );
}

function RowButton({
  icon: Icon,
  title,
  label,
  disabled,
  onClick,
  className,
}: {
  icon: LucideIcon;
  title: string;
  /** Says which plugin it is for. */
  label: string;
  disabled?: boolean;
  onClick: () => void;
  className?: string;
}) {
  return (
    <Button
      variant="ghost"
      size="icon"
      aria-label={label}
      title={title}
      disabled={disabled}
      onClick={onClick}
      className={cn("text-foreground-subtle", className)}
    >
      <Icon size={ICON.sm} />
    </Button>
  );
}

/** `Read when it is needed · 3 files`. */
function describeSkill({ applies, files }: Extract<PluginSpec, { kind: "skill" }>): string {
  const use = applies === "always" ? t("In every prompt") : t("Read when it is needed");
  if (files.length === 0) return use;
  const count = files.length === 1 ? t("1 file") : t("{count} files", { count: files.length });
  return `${use} · ${count}`;
}

function describeStatus({ enabled, spec, server }: Plugin): { text: string; tone: string } {
  if (!enabled) return { text: t("Off"), tone: "text-muted-foreground" };
  if (spec.kind !== "mcp") return { text: t("On"), tone: "text-status-done" };
  if (server?.error) return { text: t("Error"), tone: "text-status-stopped" };
  if (!server?.connected) return { text: t("Starts when an agent runs"), tone: "text-muted-foreground" };
  const count = server.tools.length;
  return { text: count === 1 ? t("1 tool") : t("{count} tools", { count }), tone: "text-status-done" };
}
