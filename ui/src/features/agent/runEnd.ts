import { t } from "@/app/i18n";
import type { AgentRunEnd } from "@/ipc/api";

/** What to tell of a run that ended before its work did; `null` when there is nothing to tell. */
export function describeEnd(end: AgentRunEnd | null): string | null {
  switch (end?.type) {
    case "failed":
      return end.message;
    case "declined":
      return end.reason
        ? t("The model declined this request: {reason}", { reason: end.reason })
        : t("The model declined this request.");
    case "step_limit":
      return t("The agent paused after many steps. Send a message to let it continue.");
    case "output_limit":
      return t("The reply reached the output limit. Ask the agent to continue.");
    case "interrupted":
      return t("The agent was interrupted. Send a message to let it continue.");
    default:
      return null;
  }
}
