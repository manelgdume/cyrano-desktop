import { Boxes, Bot, ChartNoAxesColumn, Info, ShieldCheck, UserRound, X } from "lucide-react";
import { useCallback, type ComponentType, type ReactNode } from "react";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Dialog } from "@/components/ui/dialog";
import { useSettings } from "@/app/queries/settings";
import { errorMessage, type Settings } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { useUi, type SettingsSection } from "@/stores/ui";
import { PermissionsSection } from "./PermissionsSection";
import { ModelsSection } from "./models/ModelsSection";
import { AboutSection, AgentsSection, ProfileSection } from "./sections";
import { UsageSection } from "./usage/UsageSection";
import { Swap } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { t, msg } from "@/app/i18n";

/** The sections, in the order of the side column. Render `label` with `t()`. */
const SECTIONS: {
  id: SettingsSection;
  label: string;
  icon: ReactNode;
  Body: ComponentType<{ settings: Settings }>;
}[] = [
  { id: "profile", label: msg("Profile"), icon: <UserRound size={ICON.sm} />, Body: ProfileSection },
  { id: "models", label: msg("Models"), icon: <Boxes size={ICON.sm} />, Body: ModelsSection },
  { id: "agents", label: msg("Agents"), icon: <Bot size={ICON.sm} />, Body: AgentsSection },
  {
    id: "permissions",
    label: msg("Permissions"),
    icon: <ShieldCheck size={ICON.sm} />,
    Body: PermissionsSection,
  },
  { id: "usage", label: msg("Usage"), icon: <ChartNoAxesColumn size={ICON.sm} />, Body: UsageSection },
  { id: "about", label: msg("About"), icon: <Info size={ICON.sm} />, Body: AboutSection },
];

/** Settings, over whatever is open: the sections in a side column, like the app sidebar, and the
 *  open one beside it. Escape, the close button or a click outside closes it. */
export function SettingsModal() {
  const section = useUi((ui) => ui.section);
  const goSettings = useUi((ui) => ui.goSettings);
  const openModal = useUi((ui) => ui.openModal);
  const close = useCallback(() => openModal(null), [openModal]);
  const settings = useSettings();
  const current = SECTIONS.find(({ id }) => id === section) ?? SECTIONS[0]!;

  return (
    <Dialog
      label={t("Settings")}
      onClose={close}
      size="lg"
      offset="center"
      className="h-dialog-tall flex-row bg-card"
    >
      <nav
        aria-label={t("Settings sections")}
        className="flex w-52 shrink-0 flex-col gap-px border-r border-border bg-background p-2"
      >
        <h2 className="m-0 flex h-10 items-center px-2.5 text-xs font-medium text-muted-foreground">
          {t("Settings")}
        </h2>
        {SECTIONS.map(({ id, label, icon }) => {
          const isCurrent = id === current.id;
          return (
            <button
              type="button"
              key={id}
              aria-current={isCurrent ? "page" : undefined}
              onClick={() => goSettings(id)}
              className={cn(
                "group flex h-8 items-center gap-2.5 rounded-md px-2.5 text-left text-sm",
                isCurrent
                  ? "bg-active text-foreground"
                  : "text-foreground-dim hover:bg-hover hover:text-foreground",
              )}
            >
              <span
                className={cn(
                  "flex",
                  isCurrent ? "text-foreground" : "text-foreground-subtle group-hover:text-foreground",
                )}
              >
                {icon}
              </span>
              {t(label)}
            </button>
          );
        })}
      </nav>
      <section className="flex min-w-0 flex-1 flex-col">
        <header className="flex h-12 shrink-0 items-center gap-2.5 border-b border-border pr-2 pl-5">
          <span className="flex text-foreground-subtle">{current.icon}</span>
          <h3 className="m-0 flex-1 text-sm font-medium">{t(current.label)}</h3>
          <Button
            variant="ghost"
            size="icon"
            aria-label={t("Close settings")}
            title={t("Close (Esc)")}
            onClick={close}
            className="text-foreground-subtle"
          >
            <X size={ICON.sm} />
          </Button>
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto px-8 pt-6 pb-10">
          <Swap id={current.id} className="mx-auto flex max-w-form flex-col gap-4">
            <ErrorMessage
              error={
                settings.error &&
                t("Could not load settings: {error}", { error: errorMessage(settings.error) })
              }
            />
            {settings.data && <current.Body settings={settings.data} />}
          </Swap>
        </div>
      </section>
    </Dialog>
  );
}
