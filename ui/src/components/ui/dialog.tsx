import { cva, type VariantProps } from "class-variance-authority";
import { useEffect, useRef, type ComponentProps, type ReactNode } from "react";
import { cn } from "@/lib/utils";
import { fade, motion, pop } from "@/lib/motion";

const overlayVariants = cva("fixed inset-0 z-40 flex justify-center bg-black/50 px-4 pb-10", {
  variants: {
    /** How far down the dialog hangs: `high` for tall dialogs, `low` for short confirmations.
     *  `center` is for those that keep their height. */
    offset: {
      high: "items-start pt-dialog-tall",
      default: "items-start pt-dialog",
      low: "items-start pt-dialog-low",
      center: "items-center pt-10",
    },
  },
  defaultVariants: { offset: "default" },
});

const contentVariants = cva(
  "flex max-h-full w-full flex-col overflow-hidden rounded-xl border border-border-strong bg-popover text-popover-foreground shadow-dialog",
  {
    variants: {
      size: { sm: "max-w-md", default: "max-w-dialog", lg: "max-w-dialog-lg" },
    },
    defaultVariants: { size: "default" },
  },
);

/**
 * A modal dialog with a dimmed backdrop; Escape or a click outside closes it. Mount it while it
 * should show (inside `AnimatePresence` for the exit animation). Focus moves into it and back.
 */
function Dialog({
  label,
  onClose,
  size,
  offset,
  className,
  children,
}: VariantProps<typeof contentVariants> &
  VariantProps<typeof overlayVariants> & {
    /** Accessible name of the dialog. */
    label: string;
    onClose: () => void;
    className?: string;
    children: ReactNode;
  }) {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const focusedBefore = document.activeElement as HTMLElement | null;
    const onKey = (event: KeyboardEvent) => {
      // A menu open inside the dialog takes this Escape for itself.
      if (event.key === "Escape" && !box.current?.querySelector('[data-slot="dropdown-menu-content"]')) {
        event.stopPropagation();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey, true);
    if (!box.current?.contains(document.activeElement))
      box.current?.querySelector<HTMLElement>("input, button")?.focus();
    return () => {
      window.removeEventListener("keydown", onKey, true);
      // Unless a dialog that took over from this one has it.
      if (!document.activeElement?.closest('[data-slot="dialog-content"]')) focusedBefore?.focus?.();
    };
  }, [onClose]);

  return (
    <motion.div
      data-slot="dialog-overlay"
      {...fade}
      className={overlayVariants({ offset })}
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
    >
      <motion.div
        ref={box}
        data-slot="dialog-content"
        {...pop}
        role="dialog"
        aria-modal="true"
        aria-label={label}
        className={cn(contentVariants({ size }), className)}
      >
        {children}
      </motion.div>
    </motion.div>
  );
}

function DialogHeader({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      data-slot="dialog-header"
      className={cn("flex h-12 shrink-0 items-center gap-3 border-b border-input px-4", className)}
      {...props}
    />
  );
}

function DialogTitle({ className, ...props }: ComponentProps<"h2">) {
  return <h2 data-slot="dialog-title" className={cn("m-0 text-base font-semibold", className)} {...props} />;
}

function DialogDescription({ className, ...props }: ComponentProps<"p">) {
  return (
    <p
      data-slot="dialog-description"
      className={cn("m-0 text-sm text-foreground-dim", className)}
      {...props}
    />
  );
}

function DialogBody({ className, ...props }: ComponentProps<"div">) {
  return <div data-slot="dialog-body" className={cn("flex flex-col gap-3 p-5", className)} {...props} />;
}

function DialogFooter({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      data-slot="dialog-footer"
      className={cn("flex justify-end gap-2 border-t border-input px-5 py-3", className)}
      {...props}
    />
  );
}

export { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle };
