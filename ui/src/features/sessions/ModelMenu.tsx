import { Check, ChevronRight } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { MenuSearch } from "@/components/menu-search";
import { ProviderLogo } from "@/components/provider-logo";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
} from "@/components/ui/dropdown-menu";
import { useListCursor } from "@/hooks/use-list-cursor";
import { groupBy } from "@/lib/collections";
import { ICON } from "@/lib/icons";
import { hasManyFamilies } from "@/lib/logos";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";
import type { Effort, Model } from "@/ipc/api";
import { ModelLogo } from "./ModelLogo";
import { hasOptions, ModelOptionsPanel, type OptionValues } from "./ModelOptions";

/** A model's reasoning and context choices, where the menu offers them. */
export interface ModelMenuOptions {
  values: OptionValues;
  onEffort: (effort: Effort | null) => void;
  onCompact: (threshold: number | null) => void;
}

export interface ModelMenuProps {
  open: boolean;
  onClose: () => void;
  models: Model[];
  /** The model in use, checked. */
  current: string | null;
  /** The settings default, marked as such. */
  defaultKey?: string | null;
  /** With `keepOpen`, the pick came from tuning a model's options. */
  onPick: (key: string, options?: { keepOpen: boolean }) => void;
  options?: ModelMenuOptions;
  onManage?: () => void;
  side?: "top" | "bottom";
  align?: "start" | "end";
}

/** Searchable model list grouped by provider, with each model's options folded under it. */
export function ModelMenu({ side = "top", align = "start", ...props }: ModelMenuProps) {
  return (
    <DropdownMenu
      open={props.open}
      onClose={props.onClose}
      label={t("Model")}
      side={side}
      align={align}
      className="w-80 max-h-130 overflow-hidden"
    >
      <ModelMenuBody {...props} />
    </DropdownMenu>
  );
}

/** Mounted each time the menu opens, so the search starts empty. */
function ModelMenuBody({ models, current, defaultKey, onPick, options, onManage }: ModelMenuProps) {
  const [query, setQuery] = useState("");
  const inUse = current ?? defaultKey ?? null;
  // The current model's options start unfolded.
  const [expanded, setExpanded] = useState<string | null>(inUse);
  const groups = groupBy(findModels(models, query), (model) => model.provider);
  const ordered = [...groups.values()].flat();
  const { at, setCursor, onKeyDown } = useListCursor(ordered.length, (index) => {
    if (ordered[index]) onPick(ordered[index].key);
  });

  return (
    <>
      <MenuSearch
        label={t("Search models")}
        value={query}
        onChange={(text) => {
          setQuery(text);
          setCursor(0);
        }}
        onKeyDown={onKeyDown}
      />
      <div className="-mx-1 flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pt-1">
        {ordered.length === 0 && (
          <p className="m-0 px-2 py-2 text-sm text-muted-foreground">
            {t("No models match “{query}”.", { query })}
          </p>
        )}
        {[...groups.entries()].map(([provider, list], groupIndex) => (
          <div key={provider} className="flex flex-col gap-px">
            {groupIndex > 0 && <DropdownMenuSeparator />}
            <DropdownMenuLabel className="flex items-center gap-1.5">
              <ProviderLogo id={provider} />
              {provider}
            </DropdownMenuLabel>
            {list.map((model) => {
              const index = ordered.indexOf(model);
              return (
                <ModelRow
                  key={model.key}
                  model={model}
                  checked={model.key === current}
                  isDefault={model.key === defaultKey}
                  highlighted={index === at}
                  expanded={expanded === model.key}
                  // Tuning another model's options switches to it, keeping the menu open.
                  options={
                    options &&
                    switchingFirst(
                      options,
                      () => model.key !== inUse && onPick(model.key, { keepOpen: true }),
                    )
                  }
                  onHover={() => setCursor(index)}
                  onPick={() => onPick(model.key)}
                  onToggle={() => setExpanded(expanded === model.key ? null : model.key)}
                />
              );
            })}
          </div>
        ))}
      </div>
      {onManage && (
        <>
          <DropdownMenuSeparator />
          <DropdownMenuItem onSelect={onManage}>{t("Manage providers…")}</DropdownMenuItem>
        </>
      )}
    </>
  );
}

/** Those with every word of `query` in their name or provider. */
function findModels(models: Model[], query: string): Model[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return models.filter((model) => {
    const text = `${model.label} ${model.key} ${model.provider}`.toLowerCase();
    return words.every((word) => text.includes(word));
  });
}

/** The same options, doing `first` ahead of any change. */
const switchingFirst = (options: ModelMenuOptions, first: () => unknown): ModelMenuOptions => ({
  values: options.values,
  onEffort: (effort) => {
    first();
    options.onEffort(effort);
  },
  onCompact: (threshold) => {
    first();
    options.onCompact(threshold);
  },
});

/** A model of the menu, with its options folded under it when it has them. */
function ModelRow({
  model,
  checked,
  isDefault,
  highlighted,
  expanded,
  options,
  onHover,
  onPick,
  onToggle,
}: {
  model: Model;
  checked: boolean;
  isDefault: boolean;
  /** The arrow keys or the pointer are on it. */
  highlighted: boolean;
  expanded: boolean;
  options?: ModelMenuOptions;
  onHover: () => void;
  onPick: () => void;
  /** Unfolds its options, or folds them. */
  onToggle: () => void;
}) {
  const tunable = !!options && hasOptions(model);
  const defaultMark = isDefault ? t("default") : undefined;
  return (
    <div className="flex flex-col">
      <div onMouseEnter={onHover} className={cn("flex items-center rounded-md", highlighted && "bg-hover")}>
        <div className="min-w-0 flex-1">
          <DropdownMenuItem
            onSelect={onPick}
            icon={hasManyFamilies(model.provider) && <ModelLogo model={model} />}
            shortcut={checked ? <Check size={ICON.sm} className="text-foreground" /> : defaultMark}
          >
            {model.label}
          </DropdownMenuItem>
        </div>
        {tunable && (
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t("Options for {label}", { label: model.label })}
            aria-expanded={expanded}
            title={t("Reasoning and context")}
            onClick={onToggle}
            className="mr-0.5 size-6.5"
          >
            <ChevronRight size={ICON.sm} className={cn("transition-transform", expanded && "rotate-90")} />
          </Button>
        )}
      </div>
      {options && (
        <Collapse open={expanded && tunable}>
          <ModelOptionsPanel
            model={model}
            {...options.values}
            onEffort={options.onEffort}
            onCompact={options.onCompact}
          />
        </Collapse>
      )}
    </div>
  );
}
