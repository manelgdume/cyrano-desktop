import { Check, ChevronRight, Circle, CircleDot } from "lucide-react";
import { useState } from "react";
import { msg, t } from "@/app/i18n";
import { useHistory } from "@/app/queries/sessions";
import type { Session } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";
import { countDone, currentTasks, type AgentTask } from "./tasks";

/** Render the labels through `t()`. */
const STATUS = {
  pending: { Icon: Circle, label: msg("To do"), color: "text-muted-foreground" },
  in_progress: { Icon: CircleDot, label: msg("In progress"), color: "text-foreground" },
  done: { Icon: Check, label: msg("Done"), color: "text-foreground-faint" },
} as const;

/** The steps of the agent's work, over the input: the one it is at, which unfolds to all. It goes
 *  once all are done and the agent has ended. */
export function TaskList({ session }: { session: Session }) {
  const [open, setOpen] = useState(false);
  const history = useHistory(session.id);
  const { messages = [], toolCalls = [] } = history.data ?? {};
  const tasks = currentTasks(messages, toolCalls);
  const done = countDone(tasks);
  const isOver = done === tasks.length && session.status !== "running";
  const current = tasks.find((task) => task.status === "in_progress");

  return (
    <Collapse open={tasks.length > 0 && !isOver}>
      <div className="px-6 pb-2">
        <section
          aria-label={t("Tasks")}
          className="mx-auto max-w-thread rounded-lg border border-border bg-card text-sm"
        >
          <button
            type="button"
            aria-expanded={open}
            onClick={() => setOpen((wasOpen) => !wasOpen)}
            className="flex w-full min-w-0 items-center gap-2 px-4 py-2 text-left text-muted-foreground"
          >
            <ChevronRight
              size={ICON.sm}
              aria-hidden
              className={cn("shrink-0 transition-transform", open && "rotate-90")}
            />
            <span className="shrink-0">{t("{done} of {count} tasks", { done, count: tasks.length })}</span>
            {current && !open && <span className="min-w-0 truncate text-foreground">{current.content}</span>}
          </button>
          <Collapse open={open}>
            <ul className="m-0 flex max-h-60 list-none flex-col gap-1.5 overflow-y-auto px-4 pt-0.5 pb-3">
              {tasks.map((task, index) => (
                <Task key={index} task={task} />
              ))}
            </ul>
          </Collapse>
        </section>
      </div>
    </Collapse>
  );
}

function Task({ task }: { task: AgentTask }) {
  const { Icon, label, color } = STATUS[task.status];
  return (
    <li className={cn("flex items-start gap-2", color)}>
      <Icon size={ICON.sm} aria-label={t(label)} className="mt-0.75 shrink-0" />
      <span className="min-w-0">{task.content}</span>
    </li>
  );
}
