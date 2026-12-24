import { useQuery } from "@tanstack/react-query";
import { LoaderCircle } from "lucide-react";
import { useState } from "react";
import { msg, t } from "@/app/i18n";
import { keys } from "@/app/queries/keys";
import { useUpdateSettings } from "@/app/queries/settings";
import { ErrorMessage } from "@/components/error-message";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { commands, type AgentMode, type Settings } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { ModeTools } from "./ModeTools";
import { PromptEditor } from "./PromptEditor";

const MODES: { value: AgentMode; label: string; hint: string }[] = [
  { value: "ask", label: msg("Ask"), hint: msg("Investigates and answers; never edits.") },
  { value: "agent", label: msg("Agent"), hint: msg("Changes the code and says what it did.") },
  { value: "plan", label: msg("Plan"), hint: msg("Investigates and proposes a plan to run in agent mode.") },
];

/** Each agent mode's system prompt, editable with `{{variables}}`, and the tools it has,
 *  plugins included. */
export function AgentModes({ settings }: { settings: Settings }) {
  const [mode, setMode] = useState<AgentMode>("agent");
  const update = useUpdateSettings();
  const saved = settings.agentModes[mode].prompt;
  const described = useQuery({
    queryKey: keys.agentMode(mode, saved, settings.permissionMode),
    queryFn: () => commands.describeAgentModeCommand({ agentMode: mode }),
    placeholderData: (previous, previousQuery) =>
      previousQuery?.queryKey[1] === mode ? previous : undefined,
  });
  const savePrompt = (prompt: string | null) => update.mutate({ agentModes: { [mode]: { prompt } } });

  return (
    <div className="mt-2 flex flex-col gap-3">
      <h4 className="m-0 text-sm font-medium">{t("Modes")}</h4>
      {described.isPending && (
        <p className="m-0 flex items-center gap-2 text-sm text-muted-foreground">
          <LoaderCircle size={ICON.sm} className="animate-spin" /> {t("Connecting plugins…")}
        </p>
      )}
      <ErrorMessage error={described.error ?? update.error} />
      {described.data && (
        <>
          <PromptEditor
            key={mode}
            modeSwitch={<ModeSwitch mode={mode} onChange={setMode} />}
            saved={saved}
            defaultPrompt={described.data.defaultPrompt}
            variables={described.data.variables}
            saving={update.isPending}
            onSave={savePrompt}
          />
          <ModeTools tools={described.data.tools} />
        </>
      )}
    </div>
  );
}

/** The modes, with what the chosen one does. */
function ModeSwitch({ mode, onChange }: { mode: AgentMode; onChange: (mode: AgentMode) => void }) {
  return (
    <span className="flex min-w-0 items-center gap-3">
      <ToggleGroup aria-label={t("Agent mode")} value={mode} onValueChange={onChange}>
        {MODES.map(({ value, label }) => (
          <ToggleGroupItem key={value} value={value}>
            {t(label)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <span className="truncate text-xs text-muted-foreground">
        {t(MODES.find(({ value }) => value === mode)?.hint ?? "")}
      </span>
    </span>
  );
}
