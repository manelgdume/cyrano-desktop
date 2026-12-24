import { ChevronDown, Sparkles } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";
import { useUi } from "@/stores/ui";
import { ModelLogo } from "../ModelLogo";
import { ModelMenu } from "../ModelMenu";
import { FastToggle } from "./FastToggle";
import type { SessionOptions } from "./useSessionOptions";

/** The model with its options, opening the menu that changes them, and its fast mode. */
export function ModelPicker({ options }: { options: SessionOptions }) {
  const { modelName: model, summary, defaultModel } = options;
  const goSettings = useUi((ui) => ui.goSettings);
  const [open, setOpen] = useState(false);
  return (
    <>
      <div className="relative">
        {options.noModels ? (
          <Button variant="ghost" onClick={() => goSettings("models")} className="h-7.5 px-2">
            <Sparkles size={ICON.sm} />
            {t("Connect a provider")}
          </Button>
        ) : (
          <Button
            variant="ghost"
            aria-haspopup="menu"
            aria-expanded={open}
            aria-label={
              summary
                ? t("Model: {model}, {options}", { model, options: summary })
                : t("Model: {model}", { model })
            }
            onClick={() => setOpen(!open)}
            className="h-7.5 max-w-85 px-2 text-foreground-dim"
          >
            <ModelLogo model={options.model} />
            <span className="truncate">{model}</span>
            {summary && <span className="truncate text-muted-foreground">· {summary}</span>}
            <ChevronDown size={ICON.xs} className="shrink-0 text-muted-foreground" />
          </Button>
        )}
        <ModelMenu
          open={open}
          onClose={() => setOpen(false)}
          models={options.models}
          current={options.modelKey}
          defaultKey={defaultModel}
          onPick={(key, { keepOpen } = { keepOpen: false }) => {
            if (!keepOpen) setOpen(false);
            options.pickModel(key === defaultModel ? null : key);
          }}
          options={{
            values: options.values,
            onEffort: options.pickEffort,
            onCompact: options.pickCompact,
          }}
          onManage={() => {
            setOpen(false);
            goSettings("models");
          }}
        />
      </div>
      <FastToggle options={options} />
    </>
  );
}
