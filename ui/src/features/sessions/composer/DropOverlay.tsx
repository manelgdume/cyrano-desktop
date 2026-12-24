import { Paperclip } from "lucide-react";
import { t } from "@/app/i18n";
import { ICON } from "@/lib/icons";
import { AnimatePresence, fade, motion } from "@/lib/motion";

/** Covers the composer while files are dragged over the window. */
export function DropOverlay({ open }: { open: boolean }) {
  return (
    <AnimatePresence>
      {open && (
        <motion.div
          key="drop"
          {...fade}
          className="absolute inset-0 z-20 flex items-center justify-center gap-2 rounded-xl border border-dashed border-input-focus bg-secondary text-sm text-foreground-dim"
        >
          <Paperclip size={ICON.sm} />
          {t("Drop the files to attach them")}
        </motion.div>
      )}
    </AnimatePresence>
  );
}
