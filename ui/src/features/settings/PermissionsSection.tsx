import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Check, Trash2 } from "lucide-react";
import { keys } from "@/app/queries/keys";
import { usePermissionModes, useUpdateSettings } from "@/app/queries/settings";
import { commands, type PermissionMode, type Settings } from "@/ipc/api";
import { ErrorMessage } from "@/components/error-message";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { Item, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import { SectionTitle } from "./controls";

/** When agents ask before acting, the same in every project, and the allowlist they skip asking for. */
export function PermissionsSection({ settings }: { settings: Settings }) {
  const update = useUpdateSettings();
  const modes = usePermissionModes();
  const mode = settings.permissionMode;
  const pick = (value: PermissionMode) => value !== mode && update.mutate({ permissionMode: value });
  return (
    <>
      <SectionTitle
        title={t("Permissions")}
        description={t("When agents ask before acting, in every project. Reading and searching never ask.")}
      />
      <ItemGroup role="radiogroup" aria-label={t("Permission mode")}>
        {(modes.data ?? []).map((option) => {
          const selected = option.mode === mode;
          return (
            <Item
              key={option.mode}
              role="radio"
              aria-checked={selected}
              tabIndex={0}
              onClick={() => pick(option.mode)}
              onKeyDown={(event) => {
                if (event.key === "Enter" || event.key === " ") {
                  event.preventDefault();
                  pick(option.mode);
                }
              }}
              className="cursor-pointer hover:bg-hover"
            >
              <ItemContent>
                <ItemTitle className={cn(option.risky && selected && "text-status-stopped")}>
                  {t(option.label)}
                </ItemTitle>
                <ItemDescription>{t(option.description)}</ItemDescription>
              </ItemContent>
              <span
                className={cn(
                  "flex size-4.5 shrink-0 items-center justify-center rounded-full border",
                  selected ? "border-foreground bg-foreground text-background" : "border-border-strong",
                )}
              >
                {selected && <Check size={ICON.xs} strokeWidth={3} />}
              </span>
            </Item>
          );
        })}
      </ItemGroup>
      <ErrorMessage error={modes.error ?? update.error} />
      <Allowlist muted={mode !== "allowlist"} />
    </>
  );
}

/** The "always allow" rules, shared by every project. */
function Allowlist({ muted }: { muted: boolean }) {
  const queryClient = useQueryClient();
  const rules = useQuery({
    queryKey: keys.rules,
    queryFn: () => commands.listPermissionRulesCommand().then((response) => response.rules),
  });
  const removeRule = useMutation({
    mutationFn: (ruleId: string) => commands.deletePermissionRuleCommand({ ruleId }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: keys.rules }),
  });
  const error = rules.error ?? removeRule.error;

  return (
    <div className="mt-2 flex flex-col gap-2">
      <div className="flex items-baseline justify-between gap-3">
        <h4 className="m-0 text-sm font-medium">{t("Allowlist")}</h4>
        <span className="text-xs text-muted-foreground">
          {muted ? t("Only used in “Ask unless allowed”") : t("Calls that run without asking")}
        </span>
      </div>
      <ItemGroup aria-label={t("Allowlist")} className={cn(muted && "opacity-60")}>
        {rules.data?.map((rule) => (
          <Item key={rule.id} className="py-2.5">
            <span className="w-28 shrink-0 truncate font-mono text-xs text-foreground-dim">{rule.tool}</span>
            <span className="min-w-0 flex-1 truncate font-mono text-xs text-muted-foreground">
              {rule.pattern ?? t("any input")}
            </span>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("Remove rule {tool} {pattern}", { tool: rule.tool, pattern: rule.pattern ?? "" })}
              onClick={() => removeRule.mutate(rule.id)}
              className="hover:text-status-stopped"
            >
              <Trash2 size={ICON.xs} />
            </Button>
          </Item>
        ))}
        {rules.isSuccess && rules.data.length === 0 && (
          <Item className="py-3">
            <ItemDescription>
              {t("Nothing yet. Choose “Always allow” on a permission request to add it here.")}
            </ItemDescription>
          </Item>
        )}
      </ItemGroup>
      <ErrorMessage error={error} />
    </div>
  );
}
