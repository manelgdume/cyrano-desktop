import { openUrl } from "@tauri-apps/plugin-opener";
import {
  BookOpen,
  ChevronsUpDown,
  Code2,
  ExternalLink,
  Inbox,
  Puzzle,
  Settings,
  SquarePen,
} from "lucide-react";
import { useState, type ReactNode } from "react";
import { useAppInfo, useSettings } from "@/app/queries/settings";
import { useInbox } from "@/app/queries/sessions";
import { Badge } from "@/components/ui/badge";
import { DropdownMenu, DropdownMenuItem, DropdownMenuSeparator } from "@/components/ui/dropdown-menu";
import { Kbd } from "@/components/ui/kbd";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { ICON } from "@/lib/icons";
import { cn } from "@/lib/utils";
import { LEFT_WIDTH, useUi } from "@/stores/ui";
import { useNewAgent } from "@/features/sessions/useNewAgent";
import { ProjectSidebar } from "./ProjectSidebar";
import { t } from "@/app/i18n";

const DOCS_URL = "https://cyrano.dev/docs";
const REPO_URL = "https://github.com/manelgdume/cyrano-desktop";

/** The one left column: new session, inbox and plugins on top, projects below, and the user
 *  with the settings menu at the bottom. */
export function Sidebar() {
  const page = useUi((ui) => ui.page);
  const goInbox = useUi((ui) => ui.goInbox);
  const goPlugins = useUi((ui) => ui.goPlugins);
  const leftWidth = useUi((ui) => ui.leftWidth);
  const setLeftWidth = useUi((ui) => ui.setLeftWidth);
  const newAgent = useNewAgent();
  const inbox = useInbox();
  const count = inbox.data?.length ?? 0;

  return (
    <div className="relative flex shrink-0 flex-col pr-2 pb-2 pl-2" style={{ width: leftWidth }}>
      <ResizeHandle
        label={t("Resize sidebar")}
        edge="right"
        width={leftWidth}
        min={LEFT_WIDTH.min}
        max={LEFT_WIDTH.max}
        onResize={setLeftWidth}
        onReset={() => setLeftWidth(LEFT_WIDTH.initial)}
      />
      <nav aria-label={t("Primary")} className="flex shrink-0 flex-col gap-px pt-1 pb-3">
        <NavButton
          label={t("New session")}
          hint={<Kbd className="text-foreground-faint opacity-0 group-hover:opacity-100">Ctrl N</Kbd>}
          icon={<SquarePen size={ICON.sm} />}
          disabled={!newAgent.canCreate}
          onClick={() => newAgent.create()}
        />
        <NavButton
          label={t("Inbox")}
          aria-label={count ? t("Inbox, {count}", { count }) : t("Inbox")}
          icon={<Inbox size={ICON.sm} />}
          current={page === "inbox"}
          onClick={goInbox}
          hint={count > 0 ? <Badge variant="attention">{count}</Badge> : null}
        />
        <NavButton
          label={t("Plugins")}
          icon={<Puzzle size={ICON.sm} />}
          current={page === "plugins"}
          onClick={goPlugins}
        />
      </nav>
      <ProjectSidebar />
      <UserMenu />
    </div>
  );
}

function NavButton({
  label,
  "aria-label": ariaLabel,
  icon,
  hint,
  current,
  disabled,
  onClick,
}: {
  label: string;
  "aria-label"?: string;
  icon: ReactNode;
  hint?: ReactNode;
  current?: boolean;
  disabled?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={ariaLabel}
      aria-current={current ? "page" : undefined}
      disabled={disabled}
      onClick={onClick}
      className={cn(
        "group flex h-8 items-center gap-2.5 rounded-md px-2.5 text-left text-sm disabled:opacity-40",
        current ? "bg-active text-foreground" : "text-foreground-dim hover:bg-hover hover:text-foreground",
      )}
    >
      <span
        className={cn(
          "flex",
          current ? "text-foreground" : "text-foreground-subtle group-hover:text-foreground",
        )}
      >
        {icon}
      </span>
      <span className="flex-1">{label}</span>
      {hint}
    </button>
  );
}

/** The user's name (from Settings › Profile), opening settings and help. */
function UserMenu() {
  const settings = useSettings();
  const goSettings = useUi((ui) => ui.goSettings);
  const settingsOpen = useUi((ui) => ui.modal === "settings");
  const info = useAppInfo();
  const [menu, setMenu] = useState(false);
  const name = settings.data?.profileName?.trim() || null;
  const pick = (action: () => void) => () => {
    setMenu(false);
    action();
  };

  return (
    <div className="relative shrink-0 border-t border-border pt-2">
      <button
        type="button"
        aria-haspopup="menu"
        aria-expanded={menu}
        aria-label={t("{name}: settings and help", { name: name ?? t("You") })}
        onClick={() => setMenu((wasOpen) => !wasOpen)}
        className={cn(
          "flex h-10 w-full items-center gap-2.5 rounded-md px-2 text-left",
          menu || settingsOpen ? "bg-active" : "hover:bg-hover",
        )}
      >
        <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-accent text-xs font-semibold text-foreground-soft uppercase">
          {name ? name[0] : "?"}
        </span>
        <span
          className={cn(
            "min-w-0 flex-1 truncate text-sm",
            name ? "text-foreground" : "text-muted-foreground",
          )}
        >
          {name ?? t("Set your name")}
        </span>
        <ChevronsUpDown size={ICON.sm} className="shrink-0 text-foreground-faint" />
      </button>
      <DropdownMenu
        open={menu}
        onClose={() => setMenu(false)}
        label={t("Settings and help")}
        side="top"
        className="w-60"
      >
        <DropdownMenuItem
          autoFocus
          icon={<Settings size={ICON.sm} />}
          shortcut="Ctrl ,"
          onSelect={pick(() => goSettings("profile"))}
        >
          {t("Settings")}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem
          icon={<BookOpen size={ICON.sm} />}
          shortcut={<ExternalLink size={ICON.xs} />}
          onSelect={pick(() => void openUrl(DOCS_URL))}
        >
          {t("Documentation")}
        </DropdownMenuItem>
        <DropdownMenuItem
          icon={<Code2 size={ICON.sm} />}
          shortcut={<ExternalLink size={ICON.xs} />}
          onSelect={pick(() => void openUrl(REPO_URL))}
        >
          {t("Source code")}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <div className="flex items-center justify-between px-2 pt-1.5 pb-1 text-xs text-muted-foreground">
          <span>{t("Cyrano v{version}", { version: info.data?.version ?? "…" })}</span>
          <span>{t("{license} License", { license: info.data?.license ?? "MIT" })}</span>
        </div>
      </DropdownMenu>
    </div>
  );
}
