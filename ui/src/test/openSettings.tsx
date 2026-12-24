import { SettingsModal } from "@/features/settings/SettingsModal";
import { useUi, type SettingsSection } from "@/stores/ui";
import { renderWithQuery } from "./render";

/** The settings on one of their sections, over the backend as it is. */
export function openSettings(section: SettingsSection) {
  useUi.setState({ modal: "settings", section });
  return renderWithQuery(<SettingsModal />);
}
