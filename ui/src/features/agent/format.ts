import type { Model } from "@/ipc/api";
import { toSlashes } from "@/lib/paths";
import { t } from "@/app/i18n";

/** "2 min ago" style label for an RFC 3339 timestamp. */
export function relativeTime(iso: string, now = Date.now()): string {
  const time = Date.parse(iso);
  if (Number.isNaN(time)) return "";
  const elapsed = Math.max(0, Math.round((now - time) / 1000));
  if (elapsed < 45) return t("now");
  const minutes = Math.round(elapsed / 60);
  if (minutes < 60) return t("{count} min ago", { count: minutes });
  const hours = Math.round(minutes / 60);
  if (hours < 24) return t("{count} h ago", { count: hours });
  const days = Math.round(hours / 24);
  return days === 1 ? t("yesterday") : t("{count} days ago", { count: days });
}

/** Display name for a `provider/model` key, from the model list when it is known. */
export function modelLabel(key: string | null | undefined, models: Model[] | undefined): string {
  if (!key) return t("Default model");
  const model = models?.find((listed) => listed.key === key);
  if (model) return model.label;
  const id = key.includes("/") ? key.slice(key.indexOf("/") + 1) : key;
  return prettyModelId(id);
}

/** `claude-opus-5-5` → `Opus 5.5`; other ids stay as they are. */
export function prettyModelId(id: string): string {
  const claude = id.match(/^claude-([a-z]+)-(\d+)(?:-(\d+))?$/);
  if (claude) {
    const name = claude[1]!.charAt(0).toUpperCase() + claude[1]!.slice(1);
    return `${name} ${claude[2]}${claude[3] ? `.${claude[3]}` : ""}`;
  }
  return id;
}

export function seconds(ms: number): string {
  const total = Math.max(1, Math.round(ms / 1000));
  return total < 60 ? `${total} s` : `${Math.floor(total / 60)} min ${total % 60} s`;
}

export function shortPath(path: string): { name: string; dir: string } {
  const clean = toSlashes(path);
  const slash = clean.lastIndexOf("/");
  return slash < 0 ? { name: clean, dir: "" } : { name: clean.slice(slash + 1), dir: clean.slice(0, slash) };
}
