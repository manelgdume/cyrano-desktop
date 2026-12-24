import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { addSentMessage, useUpdateSession } from "@/app/queries/sessions";
import { commands, type AgentMode, type Session } from "@/ipc/api";

/** What the agent is told when the user runs a plan. */
export const RUN_PLAN_PROMPT = "Implement the plan you proposed.";

/** What the agent is told when the user wants the plan changed. */
export const revisePlanPrompt = (feedback: string) => `Revise the plan. ${feedback}`;

export type PlanReview = ReturnType<typeof usePlanReview>;

/** Answering a plan: running it, or asking for another version with some feedback. */
export function usePlanReview(session: Session) {
  const queryClient = useQueryClient();
  const update = useUpdateSession();
  const [revising, setRevising] = useState(false);
  const [feedback, setFeedback] = useState("");

  /** Puts the session in `mode` and sends `text` as the user's next message. */
  const send = useMutation({
    mutationFn: async ({ mode, text }: { mode: AgentMode; text: string }) => {
      if (session.agentMode !== mode) await update.mutateAsync({ id: session.id, agentMode: mode });
      const { message } = await commands.sendMessageCommand({ sessionId: session.id, text });
      return message;
    },
    onSuccess: (message) => {
      addSentMessage(queryClient, message);
      setRevising(false);
      setFeedback("");
    },
  });

  return {
    revising,
    setRevising,
    feedback,
    setFeedback,
    sending: send.isPending,
    error: send.error,
    run: () => send.mutate({ mode: "agent", text: RUN_PLAN_PROMPT }),
    revise: () => {
      const text = feedback.trim();
      if (text && !send.isPending) send.mutate({ mode: "plan", text: revisePlanPrompt(text) });
    },
  };
}
