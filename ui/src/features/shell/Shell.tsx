import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, type ComponentType } from "react";
import { keys } from "@/app/queries/keys";
import { useSessions } from "@/app/queries/sessions";
import { useTerminals } from "@/app/queries/terminals";
import { revealScrollbarsOnScroll } from "@/lib/scrollbars";
import { commands } from "@/ipc/api";
import { AnimatePresence, Drawer, Swap } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { useAsk } from "@/stores/ask";
import { useConfirm } from "@/stores/confirm";
import { terminalId, useUi, type Page } from "@/stores/ui";
import { useIgnoreStrayDrops } from "@/features/attachments/useFileDrop";
import { InboxPage } from "@/features/inbox/InboxPage";
import { AskModal } from "@/features/modals/AskModal";
import { ConfirmModal } from "@/features/modals/ConfirmModal";
import { DeleteSessionModal } from "@/features/modals/DeleteSessionModal";
import { PatchModal } from "@/features/modals/PatchModal";
import { RemoveProjectModal } from "@/features/modals/RemoveProjectModal";
import { RewindModal } from "@/features/modals/RewindModal";
import { SearchModal } from "@/features/modals/SearchModal";
import { SessionsModal } from "@/features/modals/SessionsModal";
import { ShortcutsModal } from "@/features/modals/ShortcutsModal";
import { PluginsPage } from "@/features/plugins/PluginsPage";
import { SessionView } from "@/features/sessions/SessionView";
import { isEmptySession } from "@/features/sessions/status";
import { SettingsModal } from "@/features/settings/SettingsModal";
import { Sidebar } from "./Sidebar";
import { useShortcuts } from "./useShortcuts";
import { WindowBar } from "./WindowBar";

const PAGES: Record<Page, ComponentType> = {
  main: SessionView,
  inbox: InboxPage,
  plugins: PluginsPage,
};

/** App frame: window bar · sidebar (new session, inbox, plugins, projects) · main card (chat, inbox or plugins). */
export function Shell() {
  const page = useUi((ui) => ui.page);
  const leftOpen = useUi((ui) => ui.leftOpen);
  const modal = useUi((ui) => ui.modal);
  const deleteId = useUi((ui) => ui.deleteId);
  const removeProjectId = useUi((ui) => ui.removeProjectId);
  const rewind = useUi((ui) => ui.rewind);
  const asked = useConfirm((confirm) => confirm.asked);
  const question = useAsk((ask) => ask.asked);
  const patch = useAsk((ask) => ask.patch);
  const PageView = PAGES[page];
  useShortcuts();
  usePruneStaleTabs();
  useEffect(revealScrollbarsOnScroll, []);
  useDropEmptyOnLeave();
  useIgnoreStrayDrops();

  return (
    <div className="flex h-full flex-col bg-background text-foreground">
      <WindowBar />
      <div className="flex min-h-0 flex-1">
        <Drawer open={leftOpen}>
          <Sidebar />
        </Drawer>
        <Swap id={page} className={cn("mr-2 mb-2 flex min-w-0 flex-1", !leftOpen && "ml-2")}>
          <PageView />
        </Swap>
      </div>
      <AnimatePresence>
        {modal === "search" && <SearchModal key="search" />}
        {modal === "sessions" && <SessionsModal key="sessions" />}
        {modal === "shortcuts" && <ShortcutsModal key="shortcuts" />}
        {modal === "settings" && <SettingsModal key="settings" />}
        {deleteId && <DeleteSessionModal key="delete" sessionId={deleteId} />}
        {removeProjectId && <RemoveProjectModal key="remove-project" projectId={removeProjectId} />}
        {rewind && <RewindModal key="rewind" sessionId={rewind.sessionId} messageId={rewind.messageId} />}
        {patch && <PatchModal key="patch" {...patch} />}
        {question && <AskModal key="ask" {...question} />}
        {asked && <ConfirmModal key="confirm" {...asked} />}
      </AnimatePresence>
    </div>
  );
}

/** The selection and panel tabs are persisted locally: drops those of a session or a terminal
 *  that no longer exists. */
function usePruneStaleTabs() {
  const sessions = useSessions().data;
  const terminals = useTerminals().data;
  useEffect(() => {
    const { activeId, forgetSession } = useUi.getState();
    if (sessions && activeId && !sessions.some((session) => session.id === activeId)) forgetSession(activeId);
  }, [sessions]);
  useEffect(() => {
    if (!terminals) return;
    const { panelTabs, closePanelTab } = useUi.getState();
    for (const tab of panelTabs) {
      const id = terminalId(tab);
      if (id !== null && !terminals.some((terminal) => terminal.id === id)) closePanelTab(tab);
    }
  }, [terminals]);
}

/** An agent that never got a prompt is deleted once the user moves to another session, so
 *  empty sessions don't pile up. */
function useDropEmptyOnLeave() {
  const activeId = useUi((ui) => ui.activeId);
  const sessions = useSessions();
  const queryClient = useQueryClient();
  const latest = useRef(sessions.data);
  latest.current = sessions.data;
  const previous = useRef(activeId);
  useEffect(() => {
    const left = previous.current;
    previous.current = activeId;
    if (!left || left === activeId) return;
    const session = latest.current?.find((candidate) => candidate.id === left);
    // One rewound to its first prompt is empty too, but its worktree and branch stay theirs.
    if (!session || !isEmptySession(session) || session.worktreePath) return;
    void commands
      .deleteSessionCommand({ sessionId: left })
      .catch(() => {})
      .finally(() =>
        Promise.all([
          queryClient.invalidateQueries({ queryKey: keys.sessions }),
          queryClient.invalidateQueries({ queryKey: keys.git(session.projectId) }),
        ]),
      );
  }, [activeId, queryClient]);
}
