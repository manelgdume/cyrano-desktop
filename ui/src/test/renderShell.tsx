import { Shell } from "@/features/shell/Shell";
import { useUi } from "@/stores/ui";
import { startBackend } from "./backend";
import { project } from "./fakeBackend";
import { renderWithQuery } from "./render";

/** The whole app, with the project `api` unless `seed` says otherwise. It shows the session
 *  `activeId`, or the landing without one. */
export function renderShell(seed?: Parameters<typeof startBackend>[0], activeId: string | null = null) {
  startBackend({ projects: [project("p1", "api")], ...seed });
  useUi.setState({ activeId });
  return renderWithQuery(<Shell />);
}
