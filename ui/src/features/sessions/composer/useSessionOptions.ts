import { useState } from "react";
import { useModels } from "@/app/queries/models";
import { useUpdateSession } from "@/app/queries/sessions";
import { useSettings } from "@/app/queries/settings";
import { modelLabel } from "@/features/agent/format";
import type { AgentMode, Effort, Session } from "@/ipc/api";
import { changeTo } from "@/ipc/change";
import { optionsSummary, type OptionValues } from "../ModelOptions";
import { UNTOUCHED, type LandingOptions } from "./landingOptions";

export type SessionOptions = ReturnType<typeof useSessionOptions>;

/** The model, its options and the mode: the session's, or on the landing the ones the session it
 *  creates will have. */
export function useSessionOptions(session?: Session) {
  const settings = useSettings().data;
  const models = useModels();
  const update = useUpdateSession();
  const [landing, setLanding] = useState(UNTOUCHED);
  const chooseOnLanding = (choice: Partial<LandingOptions>) =>
    setLanding((options) => ({ ...options, ...choice }));

  const defaultModel = settings?.defaultModel ?? null;
  const modelKey = (session ? session.model : landing.model) ?? defaultModel;
  // A model that is not listed any more has none: the backend sorts it out.
  const model = models.data?.find((listed) => listed.key === modelKey);
  const values: OptionValues = {
    effort: (session ? session.effort : landing.effort) ?? null,
    defaultEffort: settings?.effort ?? "high",
    compactAt: (session ? session.compactAt : landing.compactAt) ?? null,
  };

  return {
    /** The choices still to apply to the session the landing creates. */
    landing,
    /** Forgets them, once that session was created. */
    resetLanding: () => setLanding(UNTOUCHED),
    models: models.data ?? [],
    noModels: models.isSuccess && models.data.length === 0,
    defaultModel,
    modelKey,
    model,
    modelName: modelLabel(modelKey, models.data),
    values,
    summary: optionsSummary(model, values),
    fast: ((session ? session.fast : landing.fast) ?? false) && !!model?.fast,
    mode: session ? session.agentMode : landing.mode,
    pickMode: (mode: AgentMode) => {
      if (session) update.mutate({ id: session.id, agentMode: mode });
      else chooseOnLanding({ mode });
    },
    /** `null` goes back to the settings default. */
    pickModel: (key: string | null) => {
      if (session) update.mutate({ id: session.id, model: changeTo(key) });
      else chooseOnLanding({ model: key });
    },
    pickEffort: (effort: Effort | null) => {
      if (session) update.mutate({ id: session.id, effort: changeTo(effort) });
      else chooseOnLanding({ effort });
    },
    pickFast: (fast: boolean) => {
      if (session) update.mutate({ id: session.id, fast });
      else chooseOnLanding({ fast });
    },
    pickCompact: (threshold: number | null) => {
      if (session) update.mutate({ id: session.id, compactAt: changeTo(threshold) });
      else chooseOnLanding({ compactAt: threshold });
    },
  };
}
