import type { ReactNode } from "react";
import type { Effort, Model } from "@/ipc/api";
import { formatTokens } from "@/lib/format";
import { Button } from "@/components/ui/button";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { t, msg } from "@/app/i18n";

/** Render through `t()`. */
export const EFFORT_LABELS: Record<Effort, string> = {
  off: msg("Off"),
  minimal: msg("Minimal"),
  low: msg("Low"),
  medium: msg("Medium"),
  high: msg("High"),
  xhigh: msg("Extra high"),
  max: msg("Max"),
};
const SHORT: Record<Effort, string> = {
  off: msg("Off"),
  minimal: msg("Min"),
  low: msg("Low"),
  medium: msg("Med"),
  high: msg("High"),
  xhigh: msg("XHigh"),
  max: msg("Max"),
};
const ORDER: Effort[] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];
/** The choice of no compaction, among the thresholds: a toggle's values are strings. */
const FULL_WINDOW = "full";

/** Same rule as the backend: the wanted level if the model takes it, else the closest one below. */
export function clampEffort(wanted: Effort, supported: Effort[]): Effort {
  if (supported.length === 0 || supported.includes(wanted)) return wanted;
  const below = supported.filter((level) => ORDER.indexOf(level) < ORDER.indexOf(wanted));
  return below.length ? below[below.length - 1]! : supported[0]!;
}

export function hasOptions(model: Model | undefined): model is Model {
  return !!model && (model.efforts.length > 0 || model.compaction.length > 0);
}

export interface OptionValues {
  /** `null`: the default from settings. */
  effort: Effort | null;
  defaultEffort: Effort;
  /** `null`: no compaction, the whole window. */
  compactAt: number | null;
}

/** What the model would run with: the session's choices, clamped to what it takes. */
function resolve(model: Model, values: OptionValues) {
  const defaultLevel = clampEffort(values.defaultEffort, model.efforts);
  return {
    level: values.effort === null ? defaultLevel : clampEffort(values.effort, model.efforts),
    compact:
      values.compactAt !== null && model.compaction.includes(values.compactAt) ? values.compactAt : null,
  };
}

/** "High · 200K ctx", shown next to the model's name. */
export function optionsSummary(model: Model | undefined, values: OptionValues): string {
  if (!hasOptions(model)) return "";
  const resolved = resolve(model, values);
  const thinking = resolved.level === "off" ? t("No thinking") : t(EFFORT_LABELS[resolved.level]);
  return [
    model.efforts.length ? thinking : null,
    resolved.compact !== null ? t("{tokens} ctx", { tokens: formatTokens(resolved.compact) }) : null,
  ]
    .filter(Boolean)
    .join(" · ");
}

interface PanelProps extends OptionValues {
  model: Model;
  onEffort: (effort: Effort | null) => void;
  onCompact: (threshold: number | null) => void;
}

/** Reasoning and context for one model, offered only as far as its API takes them. */
export function ModelOptionsPanel({ model, onEffort, onCompact, ...values }: PanelProps) {
  const resolved = resolve(model, values);
  return (
    <div
      role="group"
      aria-label={t("{label} options", { label: model.label })}
      className="flex flex-col pb-1"
    >
      {model.efforts.length > 0 && (
        <Group
          title={t("Reasoning")}
          aside={
            values.effort === null ? (
              t("default")
            ) : (
              <Button variant="link" size="xs" onClick={() => onEffort(null)}>
                {t("Use default")}
              </Button>
            )
          }
        >
          <ToggleGroup aria-label={t("Reasoning")} value={resolved.level} onValueChange={onEffort} fill>
            {model.efforts.map((level) => (
              <ToggleGroupItem
                key={level}
                value={level}
                aria-label={t(EFFORT_LABELS[level])}
                title={t(EFFORT_LABELS[level])}
              >
                {t(SHORT[level])}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </Group>
      )}
      {model.compaction.length > 0 && (
        <Group title={t("Context")}>
          <ToggleGroup
            aria-label={t("Context")}
            value={resolved.compact === null ? FULL_WINDOW : String(resolved.compact)}
            onValueChange={(value) => onCompact(value === FULL_WINDOW ? null : Number(value))}
            fill
          >
            <ToggleGroupItem value={FULL_WINDOW} aria-label={t("Full window")} title={t("Full window")}>
              {t("Full")}
            </ToggleGroupItem>
            {model.compaction.map((threshold) => (
              <ToggleGroupItem
                key={threshold}
                value={String(threshold)}
                aria-label={t("Compact at {tokens}", { tokens: formatTokens(threshold) })}
                title={t("Compact at {tokens}", { tokens: formatTokens(threshold) })}
              >
                {formatTokens(threshold)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <p className="m-0 text-xs text-muted-foreground">
            {resolved.compact === null
              ? t("Keeps every turn until the window fills.")
              : t("Older turns are summarized past {tokens}.", { tokens: formatTokens(resolved.compact) })}
          </p>
        </Group>
      )}
    </div>
  );
}

function Group({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5 px-2 pt-1.5 pb-2">
      <div className="flex items-center justify-between text-xs">
        <span className="text-foreground-subtle">{title}</span>
        <span className="text-muted-foreground">{aside}</span>
      </div>
      {children}
    </div>
  );
}
