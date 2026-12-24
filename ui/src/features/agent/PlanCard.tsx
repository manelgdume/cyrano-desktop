import { ChevronRight, ListChecks, LoaderCircle, MessageSquareText, Play } from "lucide-react";
import { useState, type KeyboardEvent } from "react";
import { t } from "@/app/i18n";
import { ErrorMessage } from "@/components/error-message";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { field, asString, type Session, type ToolCall } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { isSendKey } from "@/lib/keyboard";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { Markdown } from "./Markdown";
import { isInProgress } from "./toolCalls";
import { usePlanReview, type PlanReview } from "./usePlanReview";

interface PlanCardProps {
  call: ToolCall;
  session: Session;
  /** The newest plan of the session; earlier versions start folded. */
  latest: boolean;
  /** Nothing was asked since and the agent is idle: it can be run or revised. */
  runnable: boolean;
}

/** The plan from plan mode: run it in agent mode, or ask for another version. */
export function PlanCard({ call, session, latest, runnable }: PlanCardProps) {
  const [open, setOpen] = useState(latest);
  // A newer version folds this one.
  const [wasLatest, setWasLatest] = useState(latest);
  if (wasLatest !== latest) {
    setWasLatest(latest);
    setOpen(latest);
  }
  const review = usePlanReview(session);
  const plan = asString(field(call.meta, "plan")) ?? asString(field(call.input, "plan")) ?? "";
  const title = latest ? t("Plan") : t("Earlier plan");

  return (
    <section aria-label={title} className="overflow-hidden rounded-lg border border-border">
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="flex h-9 w-full items-center gap-2.5 bg-panel px-3 text-left hover:bg-hover"
      >
        <ListChecks size={ICON.sm} className="shrink-0 text-muted-foreground" />
        <span className={cn("flex-1 font-medium", !latest && "text-foreground-subtle")}>{title}</span>
        {isInProgress(call) && (
          <LoaderCircle
            size={ICON.sm}
            className="shrink-0 animate-spin text-muted-foreground"
            aria-label={t("Writing")}
          />
        )}
        <ChevronRight
          size={ICON.xs}
          className={cn("shrink-0 text-foreground-faint transition-transform", open && "rotate-90")}
        />
      </button>
      <Collapse open={open}>
        <div className="border-t border-border px-4 py-3">
          <Markdown text={plan} />
        </div>
      </Collapse>
      {runnable && (
        <div className="border-t border-border bg-panel">
          <Collapse open={review.revising}>
            <FeedbackForm review={review} />
          </Collapse>
          <PlanActions review={review} />
        </div>
      )}
      <ErrorMessage error={review.error} className="border-t border-border px-3 py-2 text-xs" />
    </section>
  );
}

function FeedbackForm({ review }: { review: PlanReview }) {
  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (isSendKey(event)) {
      event.preventDefault();
      review.revise();
    } else if (event.key === "Escape") {
      review.setRevising(false);
    }
  };
  return (
    <form
      className="flex flex-col gap-2 px-3 pt-2.5"
      onSubmit={(event) => {
        event.preventDefault();
        review.revise();
      }}
    >
      <Textarea
        autoFocus
        rows={2}
        aria-label={t("What should change in the plan")}
        value={review.feedback}
        onChange={(event) => review.setFeedback(event.target.value)}
        onKeyDown={onKeyDown}
        placeholder={t("What should change? e.g. keep the old API, split step 3, skip the migration…")}
        className="field-sizing-content max-h-40"
      />
    </form>
  );
}

function PlanActions({ review }: { review: PlanReview }) {
  const { revising, sending } = review;
  return (
    <div className="flex items-center gap-2 px-3 py-2">
      <span className="flex-1 text-xs text-muted-foreground">
        {revising
          ? t("The agent rewrites the plan with your feedback.")
          : t("Review the plan, then run it or ask for changes.")}
      </span>
      {revising ? (
        <>
          <Button variant="ghost" size="xs" onClick={() => review.setRevising(false)}>
            {t("Cancel")}
          </Button>
          <Button size="xs" disabled={!review.feedback.trim() || sending} onClick={review.revise}>
            {t("Revise plan")}
          </Button>
        </>
      ) : (
        <>
          <Button
            variant="outline"
            size="xs"
            disabled={sending}
            onClick={() => review.setRevising(true)}
            className="gap-1.5"
          >
            <MessageSquareText size={ICON.xs} />
            {t("Revise")}
          </Button>
          <Button size="xs" disabled={sending} onClick={review.run} className="gap-1.5">
            <Play size={ICON.xs} />
            {t("Run in agent mode")}
          </Button>
        </>
      )}
    </div>
  );
}
