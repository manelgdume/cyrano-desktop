import type { KeyboardEvent } from "react";
import { t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { Textarea } from "@/components/ui/textarea";
import { takes } from "@/features/attachments/files";
import type { AgentMode, Project, Session } from "@/ipc/api";
import type { DraftFile } from "@/lib/attachments";
import { isSendKey } from "@/lib/keyboard";
import { Collapse } from "@/lib/motion";
import { ModeMenu, MODES, nextMode } from "../ModeMenu";
import { Starters } from "../Starters";
import { StartingPoint } from "../StartingPoint";
import { isActive } from "../status";
import { AttachButton } from "./AttachButton";
import { AttachedFiles } from "./AttachedFiles";
import { ContextMeter } from "./ContextMeter";
import { DropOverlay } from "./DropOverlay";
import { ModelPicker } from "./ModelPicker";
import { SendButton } from "./SendButton";
import { StopButton } from "./StopButton";
import { useAddFiles } from "./useAddFiles";
import { useBaseBranch } from "./useBaseBranch";
import { useDrafts } from "./useDrafts";
import { useLandingInput } from "./useLandingInput";
import { useSendMessage } from "./useSendMessage";
import { useSessionOptions } from "./useSessionOptions";

/** Prompt box under the conversation, or in the middle of the landing: the message, the model picker
 *  and send. */
export function Composer({
  session,
  project,
  landing,
}: {
  session?: Session;
  project?: Project;
  landing: boolean;
}) {
  const drafts = useDrafts(session);
  const { text, files, error } = drafts.draft;
  const { addFiles, onPaste, dropping } = useAddFiles(drafts);
  const options = useSessionOptions(session);
  const { model, mode } = options;
  const { input, pickStarter } = useLandingInput(landing, drafts, options);
  const baseBranch = useBaseBranch(session, project);
  const { sending, send } = useSendMessage({
    session,
    newSession: {
      project,
      baseBranch: baseBranch.forNewSession,
      options: options.landing,
      onCreated: () => {
        options.resetLanding();
        baseBranch.reset();
      },
    },
    drafts,
    inputs: model?.inputs,
  });

  const busy = !!session && isActive(session);
  const unreadable = model ? files.filter((file) => !takes(model.inputs, file.kind)) : [];
  const hasContent = !!text.trim() || files.length > 0;
  const canSend = hasContent && unreadable.length === 0 && !sending && !busy;
  const hasTarget = !!session || !!project;

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Tab" && event.shiftKey) {
      event.preventDefault();
      options.pickMode(nextMode(mode));
    } else if (isSendKey(event)) {
      event.preventDefault();
      if (canSend) void send();
    }
  };

  return (
    <div className="relative shrink-0 px-6 pb-6">
      <div className="relative mx-auto max-w-thread rounded-xl border border-input bg-secondary shadow-raised focus-within:border-input-focus">
        <DropOverlay open={dropping} />
        <div>
          <AttachedFiles
            files={files}
            unreadable={unreadable}
            inputs={model?.inputs}
            onRemove={(id) =>
              drafts.update(drafts.key, (draft) => ({ files: draft.files.filter((file) => file.id !== id) }))
            }
          />
          <Textarea
            ref={input}
            variant="ghost"
            aria-label={t("Message for the agent")}
            rows={2}
            value={text}
            onChange={(event) => drafts.update(drafts.key, { text: event.target.value })}
            onKeyDown={onKeyDown}
            onPaste={onPaste}
            placeholder={placeholderFor(mode, session)}
            className="max-h-60 min-h-13 px-4 pt-3.5 pb-1.5 text-base leading-prose field-sizing-content"
          />
          <div className="flex flex-wrap items-center gap-0.5 px-2 pt-1 pb-2">
            <AttachButton onPick={(picked) => void addFiles(picked)} />
            <ModeMenu mode={mode} onPick={options.pickMode} />
            <ModelPicker options={options} />
            {/* One group: in a narrow window it goes to the next row whole. */}
            <div className="ml-auto flex shrink-0 items-center gap-0.5">
              <ContextMeter session={session} model={model} />
              <StopButton workingId={busy ? session.id : null} />
              <SendButton
                disabled={!canSend || !hasTarget}
                noModels={options.noModels}
                onSend={() => void send()}
              />
            </div>
          </div>
          <UnreadableFiles files={unreadable} modelName={options.modelName} />
          <ErrorMessage error={error} className="px-4 pb-2.5 text-xs" />
        </div>
      </div>
      {/* Out of the flow: the input stays where it is as they come and go. */}
      <div className="absolute inset-x-6 top-full mx-auto -mt-4 flex max-w-thread flex-col gap-4">
        <StartingPoint
          open={landing && hasTarget}
          project={session ? undefined : project}
          baseBranch={baseBranch}
        />
        <Starters open={landing && hasTarget && !hasContent && !sending} onPick={pickStarter} />
      </div>
    </div>
  );
}

/** Why it can't be sent: files the model does not take. */
function UnreadableFiles({ files, modelName }: { files: DraftFile[]; modelName: string }) {
  return (
    <Collapse open={files.length > 0}>
      <p role="status" className="m-0 px-4 pb-2.5 text-xs text-status-stopped">
        {t("{model} can't read {files}. Pick another model or remove what it can't read.", {
          model: modelName,
          files: files.map((file) => file.name).join(", "),
        })}
      </p>
    </Collapse>
  );
}

function placeholderFor(mode: AgentMode, session?: Session): string {
  if (session && isActive(session)) return t("The agent is working. Stop it to change course.");
  if (!session && mode === "agent") return t("Describe a task for a new agent…");
  return t(MODES.find((listed) => listed.value === mode)!.placeholder);
}
