import { FolderTree, GitBranch, ScrollText, Terminal as TerminalIcon, type LucideIcon } from "lucide-react";
import { msg, t } from "@/app/i18n";
import type { Terminal } from "@/ipc/api";
import { terminalId, type FixedTab, type PanelTab } from "@/stores/ui";

/** The tabs there is only one of, in the order the menu offers them. Render `label` with `t()`. */
export const FIXED_TABS: { tab: FixedTab; label: string; icon: LucideIcon }[] = [
  { tab: "changes", label: msg("Changes"), icon: GitBranch },
  { tab: "files", label: msg("Files"), icon: FolderTree },
  { tab: "output", label: msg("Git output"), icon: ScrollText },
];

/** The terminal of a tab, once it is loaded. */
export function terminalOf(tab: PanelTab | null, terminals: Terminal[] = []): Terminal | undefined {
  const id = tab && terminalId(tab);
  return id ? terminals.find((terminal) => terminal.id === id) : undefined;
}

/** What a tab says and its icon. */
export function describeTab(tab: PanelTab, terminals?: Terminal[]): { name: string; icon: LucideIcon } {
  const fixed = FIXED_TABS.find((candidate) => candidate.tab === tab);
  if (fixed) return { name: t(fixed.label), icon: fixed.icon };
  return { name: terminalOf(tab, terminals)?.title ?? t("Terminal"), icon: TerminalIcon };
}
