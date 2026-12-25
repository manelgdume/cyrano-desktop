import { TriangleAlert } from "lucide-react";
import { useRef } from "react";
import { t } from "@/app/i18n";
import { useHistory } from "@/app/queries/sessions";
import type { AgentActivity, PermissionRequest, Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { AnimatePresence, DUR, launch, motion, rise } from "@/lib/motion";
import { useLive, type Stream } from "@/stores/live";
import { feedItems, type FeedItem } from "./feedItems";
import { FeedStep } from "./FeedStep";
import { Markdown } from "./Markdown";
import { PermissionCard } from "./PermissionCard";
import { PlanCard } from "./PlanCard";
import { describeEnd } from "./runEnd";
import { SubagentCard } from "./SubagentCard";
import { ThinkingBlock } from "./ThinkingBlock";
import { isInProgress } from "./toolCalls";
import { UserBubble } from "./UserBubble";
import { useStickToBottom } from "./useStickToBottom";

/** Conversation of one agent session, kept in sync by backend events. */
export function Feed({
  session,
  launched = false,
}: {
  session: Session;
  /** Its first prompt comes from the landing: it rises from where the input was. */
  launched?: boolean;
}) {
  const history = useHistory(session.id);
  const stream = useLive((live) => live.streams[session.id]);
  const activity = useLive((live) => live.activities[session.id]);
  const error = describeEnd(session.end);
  const { box, onScroll } = useStickToBottom(session.id);

  const { messages = [], toolCalls = [], pending = [] } = history.data ?? {};
  const items = feedItems(session.id, messages, toolCalls);
  const live = !!stream && !!(stream.thinking || stream.text);
  const handoff = useHandoff(live);

  const queued = session.status === "queued";
  const waiting = pending.length > 0 || !!error;
  const working = session.status === "running" && !live && !waiting && !toolCalls.some(isInProgress);

  return (
    <div
      ref={box}
      onScroll={onScroll}
      className="scrollbar-gutter-both min-h-0 flex-1 overflow-y-auto px-6 pt-7 pb-6"
    >
      <div
        className="mx-auto flex min-h-full w-full max-w-thread flex-col gap-4.5 text-base"
        aria-live="polite"
      >
        <AnimatePresence initial={launched}>
          {items.map((item, index) => (
            <motion.div
              key={item.key}
              {...rise}
              initial={handoff ? false : rise.initial}
              {...(launched && index === 0 && launch())}
              exit={{ opacity: 0, transition: { duration: DUR.fast } }}
              className="flex flex-col"
            >
              <FeedItemView item={item} session={session} />
            </motion.div>
          ))}
        </AnimatePresence>
        {stream && <LiveReply stream={stream} />}
        {working && <Working activity={activity} />}
        <FeedTail pending={pending} error={error} queued={queued} />
      </div>
    </div>
  );
}

/** True for a moment after the live reply ends. When a streamed reply is replaced by the stored
 *  message, the stored nodes appear without animating in a second time. */
function useHandoff(live: boolean): boolean {
  const liveEndedAt = useRef<number | null>(null);
  const wasLive = useRef(live);
  if (wasLive.current && !live) liveEndedAt.current = Date.now();
  wasLive.current = live;
  return liveEndedAt.current !== null && Date.now() - liveEndedAt.current < 1500;
}

function FeedItemView({ item, session }: { item: FeedItem; session: Session }) {
  switch (item.type) {
    case "prompt":
      return (
        <UserBubble
          text={item.text}
          attachments={item.attachments}
          session={session}
          messageId={item.messageId}
        />
      );
    case "plan": {
      const busy = session.status === "running" || session.status === "queued";
      return (
        <PlanCard
          call={item.call}
          session={session}
          latest={item.state !== "replaced"}
          runnable={item.state === "open" && !busy}
        />
      );
    }
    case "tool":
      return item.call.kind === "agent" ? <SubagentCard call={item.call} /> : <FeedStep item={item} />;
    default:
      return <FeedStep item={item} />;
  }
}

/** What is being written right now. It is replaced by the stored message in the same render,
 *  so it sits outside the animated list: an exit there, however short, would show both for
 *  a frame and make the feed jump. */
function LiveReply({ stream }: { stream: Stream }) {
  return (
    <>
      {stream.thinking && (
        <motion.div key="live-thinking" {...rise} exit={undefined} className="flex flex-col">
          <ThinkingBlock text={stream.thinking} since={stream.text ? null : stream.thinkingSince} />
        </motion.div>
      )}
      {stream.text && (
        <motion.div key="live-text" {...rise} exit={undefined} className="flex flex-col">
          <Markdown text={stream.text} />
        </motion.div>
      )}
    </>
  );
}

/** Between steps (waiting for the model, or for its first words) nothing else moves: this line
 *  takes the live slot, like the other steps in progress. It shows after a short wait, so the
 *  gaps between rounds don't flash it. */
function Working({ activity }: { activity: AgentActivity | undefined }) {
  const failure = activity?.type === "retrying" ? activity.reason : null;
  return (
    <motion.p
      initial={{ opacity: 0 }}
      animate={{ opacity: 1, transition: { delay: 0.4, duration: DUR.fast } }}
      className="m-0 flex max-w-full gap-1.5 self-start py-0.5 text-sm text-muted-foreground"
    >
      <span className="shrink-0 animate-pulse-soft">{describeActivity(activity)}</span>
      {failure && (
        <span title={failure} className="min-w-0 truncate text-foreground-faint">
          {failure}
        </span>
      )}
    </motion.p>
  );
}

function describeActivity(activity: AgentActivity | undefined): string {
  switch (activity?.type) {
    case "retrying":
      return t("The provider failed. Trying again ({retry} of {retries})…", {
        retry: activity.retry,
        retries: activity.retries,
      });
    case "compacting":
      return t("Summarizing the conversation…");
    default:
      return t("Working…");
  }
}

/** What the session waits for, after everything else. While it runs the feed itself shows the
 *  work (thinking, tools, text); only a wait for a free agent slot needs saying. */
function FeedTail({
  pending,
  error,
  queued,
}: {
  pending: PermissionRequest[];
  /** Why the last run ended before its work did. */
  error: string | null;
  queued: boolean;
}) {
  return (
    <AnimatePresence initial={false}>
      {pending.map((request) => (
        <motion.div key={request.id} {...rise} className="flex flex-col">
          <PermissionCard request={request} />
        </motion.div>
      ))}
      {error && (
        <motion.div key="error" {...rise} className="flex flex-col">
          <div
            role="alert"
            className="flex gap-2.5 rounded-lg border border-danger/30 bg-card px-4 py-3 text-danger"
          >
            <TriangleAlert size={ICON.sm} className="mt-0.75 shrink-0" />
            <span className="whitespace-pre-wrap">{error}</span>
          </div>
        </motion.div>
      )}
      {queued && (
        <motion.div key="queued" {...rise} className="flex flex-col">
          <p className="m-0 text-sm text-foreground-subtle">{t("Queued until an agent slot is free…")}</p>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
