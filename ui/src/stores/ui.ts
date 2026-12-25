import { create } from "zustand";
import { persist } from "zustand/middleware";

export type Page = "main" | "plugins" | "inbox";
export type SettingsSection = "profile" | "models" | "agents" | "permissions" | "usage" | "about";
export type Modal = "search" | "sessions" | "shortcuts" | "settings" | null;
/** The tabs of the right panel there is only one of: Changes, the Files tree and what git said. */
export type FixedTab = "changes" | "files" | "output";
const TERMINAL = "term:";
/** A tab of the right panel: a fixed one, or a terminal. */
export type PanelTab = FixedTab | `${typeof TERMINAL}${string}`;
export const terminalTab = (id: string): PanelTab => `${TERMINAL}${id}`;
/** The terminal of a tab; `null` for the other tabs. */
export const terminalId = (tab: PanelTab) => (tab.startsWith(TERMINAL) ? tab.slice(TERMINAL.length) : null);

export const LEFT_WIDTH = { min: 200, max: 420, initial: 256 };
export const RIGHT_WIDTH = { min: 260, max: 720, initial: 320 };
const clamp = (width: number, { min, max }: { min: number; max: number }) =>
  Math.round(Math.min(max, Math.max(min, width)));

/** How a file opens: its diff (from Changes) or the editor (from Files). */
export type FileMode = "diff" | "edit";

export interface OpenFile {
  path: string;
  mode: FileMode;
  /** The branch it is read from, when it is not the one checked out. */
  branch?: string;
}

/** How the Changes tab lists files, and in what order. */
export type ChangesView = "list" | "tree";
export type ChangesSort = "path" | "name" | "status";

interface UiState {
  page: Page;
  section: SettingsSection;
  leftOpen: boolean;
  leftWidth: number;
  /** Selected session; `null` shows the landing for a new task. */
  activeId: string | null;
  /** Project picked on the landing. */
  homeProjectId: string | null;
  /** Collapsed projects in the sidebar (expanded by default). */
  collapsed: Record<string, boolean>;
  rightOpen: boolean;
  rightWidth: number;
  /** Tabs of the right panel, in order; Changes and Files appear at most once. */
  panelTabs: PanelTab[];
  panelTab: PanelTab | null;
  changesView: ChangesView;
  changesSort: ChangesSort;
  /** File shown in the center instead of the feed. */
  file: OpenFile | null;
  modal: Modal;
  /** Session waiting for the user to confirm its deletion. */
  deleteId: string | null;
  /** Project waiting for the user to confirm its removal. */
  removeProjectId: string | null;
  /** Prompt the user is asked to confirm rewinding to. */
  rewind: { sessionId: string; messageId: string } | null;

  goSettings: (section?: SettingsSection) => void;
  goMain: () => void;
  toggleLeft: () => void;
  showLeft: () => void;
  setLeftWidth: (width: number) => void;
  setRightWidth: (width: number) => void;
  openSession: (id: string) => void;
  /** Shows a tab in the right panel, adding it if it isn't open yet. */
  openPanelTab: (tab: PanelTab) => void;
  closePanelTab: (tab: PanelTab) => void;
  /** Leaves the session when it is the one on screen. */
  forgetSession: (id: string) => void;
  setChangesView: (view: ChangesView) => void;
  setChangesSort: (sort: ChangesSort) => void;
  goHome: (projectId?: string | null) => void;
  toggleProject: (id: string) => void;
  expandProject: (id: string) => void;
  goPlugins: () => void;
  goInbox: () => void;
  toggleRight: () => void;
  openFile: (path: string, mode?: FileMode) => void;
  /** Opens a file as a branch that is not checked out has it, to read it. */
  openBranchFile: (path: string, branch: string) => void;
  closeFile: () => void;
  openModal: (modal: Modal) => void;
  askDelete: (sessionId: string | null) => void;
  askRemoveProject: (projectId: string | null) => void;
  askRewind: (target: { sessionId: string; messageId: string } | null) => void;
}

export const useUi = create<UiState>()(
  persist(
    (set) => ({
      page: "main",
      section: "profile",
      leftOpen: true,
      leftWidth: LEFT_WIDTH.initial,
      activeId: null,
      homeProjectId: null,
      collapsed: {},
      rightOpen: true,
      rightWidth: RIGHT_WIDTH.initial,
      panelTabs: ["changes"],
      panelTab: "changes",
      changesView: "list",
      changesSort: "path",
      file: null,
      modal: null,
      deleteId: null,
      removeProjectId: null,
      rewind: null,

      goSettings: (section) => set((ui) => ({ modal: "settings", section: section ?? ui.section })),
      goMain: () => set({ page: "main" }),
      toggleLeft: () => set((ui) => ({ leftOpen: !ui.leftOpen })),
      showLeft: () => set({ leftOpen: true }),
      setLeftWidth: (width) => set({ leftWidth: clamp(width, LEFT_WIDTH) }),
      setRightWidth: (width) => set({ rightWidth: clamp(width, RIGHT_WIDTH) }),
      openSession: (id) => set({ page: "main", file: null, activeId: id }),
      openPanelTab: (tab) =>
        set((ui) => ({
          rightOpen: true,
          panelTab: tab,
          panelTabs: ui.panelTabs.includes(tab) ? ui.panelTabs : [...ui.panelTabs, tab],
        })),
      closePanelTab: (tab) =>
        set((ui) => {
          const index = ui.panelTabs.indexOf(tab);
          const panelTabs = ui.panelTabs.filter((other) => other !== tab);
          const panelTab = ui.panelTab === tab ? (panelTabs[Math.max(0, index - 1)] ?? null) : ui.panelTab;
          return { panelTabs, panelTab };
        }),
      forgetSession: (id) => set((ui) => ({ activeId: ui.activeId === id ? null : ui.activeId })),
      setChangesView: (changesView) => set({ changesView }),
      setChangesSort: (changesSort) => set({ changesSort }),
      goHome: (projectId) =>
        set((ui) => ({
          page: "main",
          file: null,
          activeId: null,
          homeProjectId: projectId ?? ui.homeProjectId,
        })),
      toggleProject: (id) => set((ui) => ({ collapsed: { ...ui.collapsed, [id]: !ui.collapsed[id] } })),
      expandProject: (id) => set((ui) => ({ collapsed: { ...ui.collapsed, [id]: false } })),
      goPlugins: () => set({ page: "plugins" }),
      goInbox: () => set({ page: "inbox" }),
      toggleRight: () => set((ui) => ({ rightOpen: !ui.rightOpen })),
      openFile: (path, mode) =>
        set((ui) => ({ page: "main", file: { path, mode: mode ?? ui.file?.mode ?? "diff" } })),
      openBranchFile: (path, branch) => set({ page: "main", file: { path, mode: "edit", branch } }),
      closeFile: () => set({ file: null }),
      openModal: (modal) => set({ modal }),
      askDelete: (deleteId) => set({ deleteId }),
      askRemoveProject: (removeProjectId) => set({ removeProjectId }),
      askRewind: (rewind) => set({ rewind }),
    }),
    {
      name: "cyrano-ui",
      partialize: (ui) => ({
        leftOpen: ui.leftOpen,
        leftWidth: ui.leftWidth,
        activeId: ui.activeId,
        homeProjectId: ui.homeProjectId,
        collapsed: ui.collapsed,
        rightOpen: ui.rightOpen,
        rightWidth: ui.rightWidth,
        panelTabs: ui.panelTabs,
        panelTab: ui.panelTab,
        changesView: ui.changesView,
        changesSort: ui.changesSort,
      }),
    },
  ),
);
