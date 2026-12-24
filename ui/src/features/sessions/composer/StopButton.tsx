import { t } from "@/app/i18n";
import { buttonVariants } from "@/components/ui/button";
import { commands } from "@/ipc/api";
import { AnimatePresence, motion, pop } from "@/lib/motion";

/** Stops the agent, there while it works. */
export function StopButton({ workingId }: { workingId: string | null }) {
  return (
    <AnimatePresence initial={false}>
      {workingId && (
        <motion.button
          key="stop"
          {...pop}
          type="button"
          aria-label={t("Stop agent")}
          title={t("Stop agent")}
          onClick={() => void commands.stopSessionCommand({ sessionId: workingId })}
          className={buttonVariants({
            variant: "outline",
            size: "icon-lg",
            className: "ml-0.5 rounded-lg bg-accent hover:bg-active",
          })}
        >
          <span className="size-2.25 rounded-xs bg-foreground" />
        </motion.button>
      )}
    </AnimatePresence>
  );
}
