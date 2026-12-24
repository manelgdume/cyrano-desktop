import { useQuery } from "@tanstack/react-query";
import { Boxes, FolderPlus, Puzzle, Settings, SquarePen, Terminal as TerminalIcon } from "lucide-react";
import { useMemo, type ReactNode } from "react";
import { t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { useProjectName } from "@/app/queries/projects";
import { useSessions } from "@/app/queries/sessions";
import { useTerminals } from "@/app/queries/terminals";
import { relativeTime } from "@/features/agent/format";
import { useAddProjectDialog } from "@/features/projects/useAddProjectDialog";
import { byLastUpdate } from "@/features/sessions/order";
import { STATUS } from "@/features/sessions/status";
import { StatusIcon } from "@/features/sessions/StatusIcon";
import { useNewAgent } from "@/features/sessions/useNewAgent";
import { useNewTerminal } from "@/features/terminal/useNewTerminal";
import { commands, type Session, type Terminal } from "@/ipc/api";
import { toSession } from "@/ipc/session";
import { ICON } from "@/lib/icons";
import { terminalTab, useUi } from "@/stores/ui";

/** Something the search finds: a session or a terminal to open, or a command to run. */
export interface SearchItem {
  id: string;
  icon: ReactNode;
  label: string;
  hint?: string;
  run: () => void;
}

/** Shorter searches only look at titles. */
const MIN_SEARCH = 2;
/** Sessions offered before anything is searched. */
const MAX_RECENT = 8;

/** The sessions, the terminals and then the commands that `query` finds; without one, the last
 *  sessions and every terminal and command. */
export function useSearchItems(query: string): SearchItem[] {
  const sessions = useSessions();
  const terminals = useTerminals();
  const toSessionItem = useSessionItem();
  const toTerminalItem = useTerminalItem();
  const commandItems = useCommandItems();
  const found = useQuery({
    queryKey: keys.search(query),
    queryFn: () =>
      commands.searchSessionsCommand({ query }).then((response) => response.sessions.map(toSession)),
    enabled: query.length >= MIN_SEARCH,
    staleTime: 5_000,
  });

  const lower = query.toLowerCase();
  const matches = (text: string) => text.toLowerCase().includes(lower);
  const recent = useMemo(() => [...(sessions.data ?? [])].sort(byLastUpdate), [sessions.data]);
  const listed =
    query.length >= MIN_SEARCH
      ? (found.data ?? recent.filter((session) => matches(session.title)))
      : recent.slice(0, MAX_RECENT);
  return [
    ...listed.map(toSessionItem),
    ...(terminals.data ?? []).filter((terminal) => matches(terminal.title)).map(toTerminalItem),
    ...commandItems.filter((command) => matches(command.label)),
  ];
}

function useSessionItem() {
  const openSession = useUi((ui) => ui.openSession);
  const projectName = useProjectName();
  return ({ id, status, title, projectId, updatedAt }: Session): SearchItem => ({
    id,
    icon: <StatusIcon status={status} />,
    label: title,
    hint: `${projectName(projectId)} · ${t(STATUS[status].meta)} · ${relativeTime(updatedAt)}`,
    run: () => openSession(id),
  });
}

function useTerminalItem() {
  const openPanelTab = useUi((ui) => ui.openPanelTab);
  const projectName = useProjectName();
  return ({ id, title, projectId }: Terminal): SearchItem => ({
    id,
    icon: <TerminalIcon size={ICON.sm} />,
    label: title,
    hint: `${projectName(projectId)} · ${t("terminal")}`,
    run: () => openPanelTab(terminalTab(id)),
  });
}

function useCommandItems(): SearchItem[] {
  const goPlugins = useUi((ui) => ui.goPlugins);
  const goSettings = useUi((ui) => ui.goSettings);
  const newAgent = useNewAgent();
  const newTerminal = useNewTerminal();
  const createProject = useAddProjectDialog();
  return [
    {
      id: "c-agent",
      icon: <SquarePen size={ICON.sm} />,
      label: t("New agent"),
      hint: "Ctrl N",
      run: () => newAgent.create(),
    },
    {
      id: "c-term",
      icon: <TerminalIcon size={ICON.sm} />,
      label: t("New terminal"),
      hint: "Ctrl `",
      run: () => newTerminal.create(),
    },
    {
      id: "c-proj",
      icon: <FolderPlus size={ICON.sm} />,
      label: t("Add project…"),
      run: createProject.pick,
    },
    { id: "c-plugins", icon: <Puzzle size={ICON.sm} />, label: t("Plugins"), run: goPlugins },
    {
      id: "c-models",
      icon: <Boxes size={ICON.sm} />,
      label: t("Models and API keys"),
      run: () => goSettings("models"),
    },
    {
      id: "c-settings",
      icon: <Settings size={ICON.sm} />,
      label: t("Settings"),
      hint: "Ctrl ,",
      run: () => goSettings(),
    },
  ];
}
