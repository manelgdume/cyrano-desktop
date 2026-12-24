import { cva, type VariantProps } from "class-variance-authority";
import { Check, ChevronRight } from "lucide-react";
import {
  createContext,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactNode,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import { Button } from "./button";
import { ICON } from "@/lib/icons";
import { EDGE, fitWithin, visibleTop, visibleWidth } from "@/lib/placement";
import { cn } from "@/lib/utils";
import { AnimatePresence, motion, pop } from "@/lib/motion";
import { t } from "@/app/i18n";

const contentVariants = cva(
  "absolute z-30 flex w-55 flex-col gap-px rounded-lg border border-border-strong bg-popover p-1 text-popover-foreground shadow-popover",
  {
    variants: {
      /** Which side of the trigger it opens on. The trigger's wrapper must be `relative`. */
      side: { bottom: "top-full mt-1", top: "bottom-full mb-1" },
      align: { start: "left-0", end: "right-0" },
    },
    defaultVariants: { side: "bottom", align: "start" },
  },
);

/** The submenu a menu has open, if any; only one at a time. */
interface Submenus {
  open: string | null;
  /** Opens one, or with `null` closes it, at once. */
  show: (id: string | null) => void;
  /** The same for a pointer passing by: it has to stay, so moving diagonally into an open
   *  submenu does not lose it on the way. */
  hover: (id: string | null) => void;
}
const SubmenusContext = createContext<Submenus | null>(null);

/** How long, in ms, the pointer stays on an item before its submenu takes over. */
const HOVER_DELAY = 140;

function MenuItems({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState<string | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const submenus = useMemo<Submenus>(() => {
    const show = (id: string | null) => {
      clearTimeout(timer.current);
      setOpen(id);
    };
    const hover = (id: string | null) => {
      clearTimeout(timer.current);
      timer.current = setTimeout(() => setOpen(id), HOVER_DELAY);
    };
    return { open: null, show, hover };
  }, []);
  return (
    <SubmenusContext value={useMemo(() => ({ ...submenus, open }), [submenus, open])}>
      {children}
    </SubmenusContext>
  );
}

/** Where a key goes from the item at `from` (-1 when none has the focus), counting from the end when
 *  negative. */
function nextIndex(key: string, from: number, count: number): number {
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  if (key === "ArrowDown") return from + 1;
  return from < 0 ? -1 : from - 1;
}

/** Up, Down, Home and End move through the items of the menu they are pressed in. */
function moveFocus(event: ReactKeyboardEvent<HTMLElement>) {
  if (event.defaultPrevented || !["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
  if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement) return;
  const items = [...event.currentTarget.querySelectorAll<HTMLElement>('[role^="menuitem"]:not(:disabled)')];
  if (items.length === 0) return;
  event.preventDefault();
  const focused = items.indexOf(document.activeElement as HTMLElement);
  items.at(nextIndex(event.key, focused, items.length) % items.length)?.focus();
}

interface MenuPlace extends VariantProps<typeof contentVariants> {
  /** Viewport point to open at, for a context menu. */
  at?: { x: number; y: number };
}

/** What keeps a menu in sight where it opens: moved sideways if a panel or the window would cut
 *  it, and scrolling if the window is too short for it. */
function useFit(box: RefObject<HTMLElement | null>, { side, align, at }: MenuPlace): CSSProperties {
  const [fit, setFit] = useState<CSSProperties>({});
  const { x, y } = at ?? {};
  useLayoutEffect(() => {
    const menu = box.current;
    if (!menu) return;
    // The offsets leave out the animation, which moves and scales it.
    const { offsetWidth, offsetHeight, offsetTop, offsetParent } = menu;
    const anchor = offsetParent?.getBoundingClientRect() ?? new DOMRect();
    const origin = x === undefined ? anchor.left : 0;
    const left = x ?? (align === "end" ? anchor.right - offsetWidth : anchor.left);
    const bounds = x === undefined ? visibleWidth(menu) : { start: 0, end: window.innerWidth };
    const { start, size } = fitWithin(left, offsetWidth, bounds);
    const top = y ?? anchor.top + offsetTop;
    const room =
      side === "top" ? top + offsetHeight - visibleTop(menu) - EDGE : window.innerHeight - top - EDGE;
    setFit({
      ...(start !== left && { left: start - origin, right: "auto" }),
      ...(size !== offsetWidth && { width: size }),
      ...(offsetHeight > room && { maxHeight: room, overflowY: "auto" }),
    });
  }, [box, side, align, x, y]);
  return fit;
}

interface MenuContentProps extends MenuPlace {
  /** Accessible name of the menu. */
  label: string;
  /** `dialog` for a panel of controls rather than a list of commands. */
  role?: "menu" | "dialog";
  className?: string;
  children: ReactNode;
}

/** The menu itself, mounted each time it opens. */
function MenuContent({ label, side, align, at, role = "menu", className, children }: MenuContentProps) {
  const box = useRef<HTMLDivElement>(null);
  const fit = useFit(box, { side, align, at });
  // Grow out of the corner the menu is anchored to.
  const origin = `${align === "end" ? "right" : "left"} ${side === "top" ? "bottom" : "top"}`;
  return (
    <motion.div
      ref={box}
      data-slot="dropdown-menu-content"
      role={role}
      aria-label={label}
      {...pop}
      style={{
        ...(at
          ? { position: "fixed", left: at.x, top: at.y, transformOrigin: "left top" }
          : { transformOrigin: origin }),
        ...fit,
      }}
      onKeyDown={role === "menu" ? moveFocus : undefined}
      className={cn(contentVariants({ side: at ? null : side, align: at ? null : align }), className)}
    >
      <MenuItems>{children}</MenuItems>
    </motion.div>
  );
}

/**
 * A popover menu with a click-away backdrop; closes on Escape. It opens next to its trigger
 * (`side` / `align`), or at a point on screen for a context menu (`at`).
 */
function DropdownMenu({
  open,
  onClose,
  ...content
}: MenuContentProps & {
  open: boolean;
  onClose: () => void;
}) {
  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  return (
    <AnimatePresence>
      {open && (
        <>
          <button
            key="backdrop"
            type="button"
            aria-label={t("Close menu")}
            tabIndex={-1}
            onClick={onClose}
            className="fixed inset-0 z-20 cursor-default"
          />
          <MenuContent key="menu" {...content} />
        </>
      )}
    </AnimatePresence>
  );
}

const itemClass =
  "flex h-7.5 shrink-0 items-center gap-2.5 rounded-md px-2 text-left text-sm hover:bg-hover disabled:opacity-40 disabled:hover:bg-transparent";

function DropdownMenuItem({
  onSelect,
  icon,
  shortcut,
  disabled,
  autoFocus,
  checked,
  variant = "default",
  title,
  className,
  children,
}: {
  onSelect?: () => void;
  icon?: ReactNode;
  /** Text at the end of the row: a shortcut or a hint. */
  shortcut?: ReactNode;
  disabled?: boolean;
  autoFocus?: boolean;
  /** One of several options: whether it is the chosen one. Its check takes the icon's place. */
  checked?: boolean;
  variant?: "default" | "destructive";
  /** Tooltip, for a text that may not fit. */
  title?: string;
  className?: string;
  children: ReactNode;
}) {
  const submenus = useContext(SubmenusContext);
  return (
    <button
      data-slot="dropdown-menu-item"
      type="button"
      role={checked === undefined ? "menuitem" : "menuitemradio"}
      aria-checked={checked}
      onMouseEnter={() => submenus?.hover(null)}
      autoFocus={autoFocus}
      disabled={disabled}
      title={title}
      onClick={onSelect}
      className={cn(
        itemClass,
        variant === "destructive" ? "text-status-stopped" : "text-foreground",
        className,
      )}
    >
      {icon && <span className="flex text-foreground-subtle">{icon}</span>}
      {checked !== undefined && (
        <span className="flex w-3.5 shrink-0">{checked && <Check size={ICON.sm} />}</span>
      )}
      <span className="min-w-0 flex-1 truncate">{children}</span>
      {shortcut && <span className="text-xs text-muted-foreground">{shortcut}</span>}
    </button>
  );
}

/**
 * An item that opens a menu beside it: on hover, a click, or the right arrow. The submenu goes to
 * the side with room, and leaves the panel it is in, which would clip it.
 */
function DropdownMenuSub({
  label,
  disabled,
  className,
  children,
}: {
  label: string;
  disabled?: boolean;
  className?: string;
  children: ReactNode;
}) {
  const id = useId();
  const submenus = useContext(SubmenusContext);
  const trigger = useRef<HTMLButtonElement>(null);
  /** It was opened from the keyboard, which goes on inside. */
  const [focusInside, setFocusInside] = useState(false);
  const open = submenus?.open === id && !disabled;
  const show = ({ byKeyboard }: { byKeyboard: boolean }) => {
    setFocusInside(byKeyboard);
    submenus?.show(id);
  };
  return (
    <>
      <button
        ref={trigger}
        data-slot="dropdown-menu-sub-trigger"
        type="button"
        role="menuitem"
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={disabled}
        onMouseEnter={() => {
          setFocusInside(false);
          submenus?.hover(id);
        }}
        // A click made with Enter or the space bar has no `detail`.
        onClick={(event) => show({ byKeyboard: event.detail === 0 })}
        onKeyDown={(event) => {
          if (event.key !== "ArrowRight") return;
          event.preventDefault();
          show({ byKeyboard: true });
        }}
        className={cn(itemClass, open && "bg-active hover:bg-active", className)}
      >
        <span className="min-w-0 flex-1 truncate">{label}</span>
        <ChevronRight size={ICON.sm} className="shrink-0 text-muted-foreground" />
      </button>
      {createPortal(
        <AnimatePresence propagate>
          {open && (
            <SubmenuContent
              key="submenu"
              label={label}
              trigger={trigger.current}
              focusInside={focusInside}
              onEnter={() => submenus?.hover(id)}
              onLeave={() => {
                trigger.current?.focus();
                submenus?.show(null);
              }}
            >
              {children}
            </SubmenuContent>
          )}
        </AnimatePresence>,
        document.body,
      )}
    </>
  );
}

function SubmenuContent({
  label,
  trigger,
  focusInside,
  onEnter,
  onLeave,
  children,
}: {
  label: string;
  trigger: HTMLElement | null;
  focusInside: boolean;
  onEnter: () => void;
  /** Goes back to the item it belongs to. */
  onLeave: () => void;
  children: ReactNode;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState({ left: 0, top: 0, origin: "left top" });
  useLayoutEffect(() => {
    if (!box.current || !trigger) return;
    const { offsetWidth: width, offsetHeight: height } = box.current;
    const item = trigger.getBoundingClientRect();
    const fits = item.right + width + EDGE <= window.innerWidth;
    setPlace({
      left: fits ? item.right : Math.max(EDGE, item.left - width),
      // Its first item lines up with this one, past the border and padding.
      top: Math.max(EDGE, Math.min(item.top - 5, window.innerHeight - height - EDGE)),
      origin: fits ? "left top" : "right top",
    });
  }, [trigger]);
  useEffect(() => {
    if (focusInside) box.current?.querySelector<HTMLElement>('[role^="menuitem"]:not(:disabled)')?.focus();
  }, [focusInside]);
  return (
    <motion.div
      ref={box}
      data-slot="dropdown-menu-sub-content"
      role="menu"
      aria-label={label}
      {...pop}
      style={{ left: place.left, top: place.top, transformOrigin: place.origin }}
      onMouseEnter={onEnter}
      onKeyDown={(event) => {
        moveFocus(event);
        if (event.key === "ArrowLeft") onLeave();
        // Its keys are not for the menu it came out of.
        event.stopPropagation();
      }}
      className="fixed z-30 flex max-h-full w-60 flex-col gap-px overflow-y-auto rounded-lg border border-border-strong bg-popover p-1 text-popover-foreground shadow-popover"
    >
      <MenuItems>{children}</MenuItems>
    </motion.div>
  );
}

function DropdownMenuLabel({ className, children }: { className?: string; children: ReactNode }) {
  return (
    <div
      data-slot="dropdown-menu-label"
      className={cn(
        "px-2 pt-1.5 pb-0.5 text-2xs font-semibold tracking-wide text-muted-foreground uppercase",
        className,
      )}
    >
      {children}
    </div>
  );
}

function DropdownMenuSeparator() {
  return <div data-slot="dropdown-menu-separator" role="separator" className="m-1 h-px bg-input" />;
}

/**
 * A button that opens a menu under it. `children` gets `close`, for items that act and
 * close the menu.
 */
function DropdownMenuButton({
  label,
  trigger,
  variant = "ghost",
  align = "end",
  className,
  children,
}: {
  /** Accessible name of the menu. */
  label: string;
  /** What the button shows. */
  trigger: ReactNode;
  variant?: "ghost" | "outline";
  align?: "start" | "end";
  /** Classes of the menu, such as its width. */
  className?: string;
  children: (close: () => void) => ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  return (
    <span className="relative">
      <Button variant={variant} size="xs" aria-expanded={open} onClick={() => setOpen(!open)}>
        {trigger}
      </Button>
      <DropdownMenu open={open} onClose={close} label={label} align={align} className={className}>
        {children(close)}
      </DropdownMenu>
    </span>
  );
}

export {
  DropdownMenu,
  DropdownMenuButton,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuSub,
};
