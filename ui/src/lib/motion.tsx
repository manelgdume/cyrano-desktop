// Shared motion vocabulary. Every UI state change goes through one of these so durations and
// curves stay consistent; colour, border and opacity changes are animated globally in styles.css.
import { AnimatePresence, motion, MotionConfig, type HTMLMotionProps, type Transition } from "motion/react";
import type { CSSProperties, ReactNode } from "react";
import { cn } from "@/lib/utils";

/** Durations in seconds, matching the --dur-* tokens in styles.css. */
export const DUR = { fast: 0.12, base: 0.18, slow: 0.26 } as const;
/** Decelerating curve, matching --ease-out. */
export const EASE = [0.2, 0, 0, 1] as const;

export const base: Transition = { duration: DUR.base, ease: EASE };
export const slow: Transition = { duration: DUR.slow, ease: EASE };
/** The input of a new session on its way to the bottom, and its first prompt on its way up. */
export const dock: Transition = { duration: 0.45, ease: EASE };
/** For things that slide between places (active tab, selected pill). */
export const glide: Transition = { type: "spring", stiffness: 520, damping: 42, mass: 0.7 };

/** App-wide defaults; honours the OS "reduce motion" setting. */
export function MotionRoot({ children }: { children: ReactNode }) {
  return (
    <MotionConfig reducedMotion="user" transition={base}>
      {children}
    </MotionConfig>
  );
}

/** Menus, popovers and dialogs: fade with a slight rise and scale. */
export const pop = {
  initial: { opacity: 0, scale: 0.97, y: 4 },
  animate: { opacity: 1, scale: 1, y: 0 },
  exit: { opacity: 0, scale: 0.97, y: 4, transition: { duration: DUR.fast, ease: EASE } },
};

export const fade = {
  initial: { opacity: 0 },
  animate: { opacity: 1 },
  exit: { opacity: 0, transition: { duration: DUR.fast, ease: EASE } },
};

/** New items in a feed or list: fade in from slightly below. */
export const rise = {
  initial: { opacity: 0, y: 6 },
  animate: { opacity: 1, y: 0 },
  exit: { opacity: 0, transition: { duration: DUR.fast, ease: EASE } },
};

/** The first prompt of a session: from about where the input was, up to its place. */
export const launch = () => ({
  initial: { opacity: 0, y: window.innerHeight / 4 },
  animate: { opacity: 1, y: 0 },
  transition: { ...dock, opacity: base },
});

/** Height in and out. Content is clipped only while it moves, so menus inside can overflow. */
export const collapse = {
  initial: { height: 0, opacity: 0, overflow: "hidden" },
  animate: { height: "auto", opacity: 1, transitionEnd: { overflow: "visible" } },
  exit: { height: 0, opacity: 0, overflow: "hidden" },
};

/** Opens and closes its content by animating height (disclosures, errors, list rows). */
export function Collapse({
  open,
  children,
  className,
  style,
}: {
  open: boolean;
  children: ReactNode;
  className?: string;
  style?: CSSProperties;
}) {
  return (
    <AnimatePresence initial={false}>
      {open && (
        <motion.div key="collapse" {...collapse} transition={base} style={style} className={className}>
          {children}
        </motion.div>
      )}
    </AnimatePresence>
  );
}

/** One row of a list that grows in and shrinks out; use inside <AnimatePresence initial={false}>. */
export function Row({ children, className, ...rest }: HTMLMotionProps<"div">) {
  return (
    <motion.div {...collapse} transition={base} className={className} {...rest}>
      {children}
    </motion.div>
  );
}

/** Cross-fades its content whenever `id` changes (page, view or tab switches). */
export function Swap({ id, children, className }: { id: string; children: ReactNode; className?: string }) {
  return (
    <AnimatePresence mode="wait" initial={false}>
      <motion.div key={id} {...fade} transition={{ duration: DUR.fast, ease: EASE }} className={className}>
        {children}
      </motion.div>
    </AnimatePresence>
  );
}

/** A side column that slides open and closed by animating its width. */
export function Drawer({
  open,
  children,
  className,
}: {
  open: boolean;
  children: ReactNode;
  className?: string;
}) {
  return (
    <AnimatePresence initial={false}>
      {open && (
        <motion.div
          key="drawer"
          initial={{ width: 0, opacity: 0, overflow: "hidden" }}
          animate={{ width: "auto", opacity: 1, transitionEnd: { overflow: "visible" } }}
          exit={{ width: 0, opacity: 0, overflow: "hidden" }}
          transition={slow}
          className={cn("flex shrink-0", className)}
        >
          {children}
        </motion.div>
      )}
    </AnimatePresence>
  );
}

/** Swaps one small glyph for another (status icons, toggled icons) with a quick scale-fade. */
export function GlyphSwap({
  id,
  children,
  className,
}: {
  id: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <AnimatePresence mode="popLayout" initial={false}>
      <motion.span
        key={id}
        initial={{ opacity: 0, scale: 0.6 }}
        animate={{ opacity: 1, scale: 1 }}
        exit={{ opacity: 0, scale: 0.6, transition: { duration: DUR.fast } }}
        transition={base}
        className={cn("inline-flex", className)}
      >
        {children}
      </motion.span>
    </AnimatePresence>
  );
}

export { AnimatePresence, motion };
