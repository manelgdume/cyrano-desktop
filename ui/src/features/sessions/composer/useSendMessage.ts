import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { t } from "@/app/i18n";
import { addSentMessage, useStartAgentSession, useUpdateSession } from "@/app/queries/sessions";
import { toSend } from "@/features/attachments/files";
import { commands, errorMessage, type ModelInputs, type Project, type Session } from "@/ipc/api";
import { useUi } from "@/stores/ui";
import { changesFor, type LandingOptions } from "./landingOptions";
import { EMPTY_DRAFT, type Drafts } from "./useDrafts";

/** What the session created on the landing is like. */
export interface NewSession {
  project?: Project;
  baseBranch: string | null;
  options: LandingOptions;
  /** It exists: the next one starts from the defaults. */
  onCreated: () => void;
}

/** Sends the draft to the session, or to one created for it on the landing. */
export function useSendMessage({
  session,
  newSession,
  drafts,
  inputs,
}: {
  session?: Session;
  newSession: NewSession;
  drafts: Drafts;
  /** What the model can read. */
  inputs?: ModelInputs;
}) {
  const queryClient = useQueryClient();
  const start = useStartAgentSession();
  const update = useUpdateSession();
  const openSession = useUi((ui) => ui.openSession);
  const [sending, setSending] = useState(false);

  const send = async () => {
    const { project, baseBranch, options, onCreated } = newSession;
    const text = drafts.draft.text.trim();
    const { files } = drafts.draft;
    // Opening the new session below changes which draft is on screen: the text and any error
    // follow the send to the session it went to.
    const from = drafts.key;
    let target: Pick<Session, "id"> | undefined = session;
    setSending(true);
    drafts.update(from, { error: null });
    try {
      const attachments = await toSend(files, inputs);
      if (!target) {
        if (!project) throw new Error(t("Add a project first."));
        target = await start.mutateAsync({ projectId: project.id, baseBranch });
        const changes = changesFor(options);
        if (changes) target = await update.mutateAsync({ id: target.id, ...changes });
        drafts.update(from, EMPTY_DRAFT);
        drafts.update(target.id, { text, files });
        openSession(target.id);
        onCreated();
      }
      const { message } = await commands.sendMessageCommand({ sessionId: target.id, text, attachments });
      addSentMessage(queryClient, message);
      drafts.update(target.id, { text: "", files: [] });
    } catch (failure) {
      drafts.update(target?.id ?? from, { error: errorMessage(failure) });
    } finally {
      setSending(false);
    }
  };

  return { sending, send };
}
