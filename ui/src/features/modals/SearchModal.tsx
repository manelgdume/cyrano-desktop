import { Search } from "lucide-react";
import { useEffect, useState, type KeyboardEvent } from "react";
import { t } from "@/app/i18n";
import { Dialog } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { ICON } from "@/lib/icons";
import { AnimatePresence, glide, motion, Row } from "@/lib/motion";
import { useUi } from "@/stores/ui";
import { useSearchItems, type SearchItem } from "./useSearchItems";

/** Ctrl+K: find a session by title or by what was said in it, or run a command. */
export function SearchModal() {
  const openModal = useUi((ui) => ui.openModal);
  const [text, setText] = useState("");
  const [cursor, setCursor] = useState(0);
  const query = text.trim();
  const items = useSearchItems(query);
  const last = Math.max(0, items.length - 1);
  // The list gets shorter when what the backend found arrives.
  const at = Math.min(cursor, last);

  useEffect(() => setCursor(0), [query]);

  const pick = (item?: SearchItem) => {
    if (!item) return;
    openModal(null);
    item.run();
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setCursor(Math.min(last, at + 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setCursor(Math.max(0, at - 1));
    } else if (event.key === "Enter") {
      event.preventDefault();
      pick(items[at]);
    }
  };

  return (
    <Dialog label={t("Search")} onClose={() => openModal(null)}>
      <label className="flex h-12 shrink-0 items-center gap-2.5 border-b border-input px-4 text-muted-foreground">
        <Search size={ICON.sm} />
        <Input
          variant="ghost"
          autoFocus
          aria-label={t("Search sessions and commands")}
          value={text}
          onChange={(event) => setText(event.target.value)}
          onKeyDown={onKeyDown}
          placeholder={t("Search sessions, or type a command")}
          className="text-base"
        />
      </label>
      <div role="listbox" aria-label={t("Results")} className="min-h-0 overflow-y-auto p-1.5">
        <AnimatePresence initial={false}>
          {items.length === 0 && (
            <Row key="none">
              <p className="m-3 text-muted-foreground">{t("No sessions match.")}</p>
            </Row>
          )}
          {items.map((item, index) => (
            <Row key={item.id}>
              <Result
                item={item}
                selected={index === at}
                onHover={() => setCursor(index)}
                onPick={() => pick(item)}
              />
            </Row>
          ))}
        </AnimatePresence>
      </div>
    </Dialog>
  );
}

function Result({
  item,
  selected,
  onHover,
  onPick,
}: {
  item: SearchItem;
  selected: boolean;
  onHover: () => void;
  onPick: () => void;
}) {
  return (
    <button
      type="button"
      role="option"
      aria-selected={selected}
      onMouseEnter={onHover}
      onClick={onPick}
      className="relative flex h-9 w-full items-center gap-2.5 rounded-md px-2.5 text-left"
    >
      {selected && (
        <motion.span
          layoutId="search-selection"
          transition={glide}
          className="absolute inset-0 rounded-md bg-active"
        />
      )}
      <span className="relative flex w-4 shrink-0 justify-center text-foreground-subtle">{item.icon}</span>
      <span className="relative min-w-0 truncate text-foreground">{item.label}</span>
      <span className="relative ml-auto shrink-0 truncate pl-3 text-xs text-muted-foreground">
        {item.hint}
      </span>
    </button>
  );
}
