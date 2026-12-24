import { Plus, Search } from "lucide-react";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { useListCursor } from "@/hooks/use-list-cursor";
import { errorMessage } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { AnimatePresence, glide, motion, Row } from "@/lib/motion";
import { usePromise } from "@/hooks/use-promise";
import { cn } from "@/lib/utils";
import type { AskedChoice, AskedText } from "@/stores/ask";

/** The question put by `promptText()` or `pickOne()`. One dialog for both: a question that
 *  follows another takes its place in it. */
export function AskModal(asked: AskedText | AskedChoice) {
  const { answer } = asked;
  const cancel = useCallback(() => answer(null), [answer]);
  const text = asked.type === "text";
  return (
    <Dialog
      label={asked.title}
      onClose={cancel}
      size={text ? "sm" : "default"}
      offset={text ? "low" : "default"}
    >
      {asked.type === "text" ? (
        <TextForm key={asked.id} {...asked} onCancel={cancel} />
      ) : (
        <ChoiceList key={asked.id} {...asked} />
      )}
    </Dialog>
  );
}

function TextForm({
  title,
  body,
  value = "",
  placeholder,
  action,
  optional,
  answer,
  onCancel,
}: AskedText & { onCancel: () => void }) {
  const [text, setText] = useState(value);
  const field = useId();
  const ready = optional || text.trim() !== "";
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) answer(text.trim());
      }}
    >
      <DialogBody>
        <DialogTitle>
          <label htmlFor={field}>{title}</label>
        </DialogTitle>
        {body && <DialogDescription>{body}</DialogDescription>}
        <Input
          id={field}
          autoFocus
          onFocus={(event) => event.target.select()}
          value={text}
          onChange={(event) => setText(event.target.value)}
          placeholder={placeholder}
          spellCheck={false}
        />
      </DialogBody>
      <DialogFooter>
        <Button variant="outline" onClick={onCancel} className="text-foreground">
          {t("Cancel")}
        </Button>
        <Button type="submit" disabled={!ready}>
          {action}
        </Button>
      </DialogFooter>
    </form>
  );
}

function ChoiceList({ title, placeholder, empty, choices, create, answer }: AskedChoice) {
  const { data, error } = usePromise(choices);
  const [query, setQuery] = useState("");
  const list = useRef<HTMLDivElement>(null);
  const typed = query.trim();
  const found = (data ?? []).filter((choice) => choice.label.toLowerCase().includes(typed.toLowerCase()));
  const rows = found.map((choice) => ({ ...choice, created: false }));
  if (create && data && typed && !data.some((choice) => choice.value === typed))
    rows.push({ value: typed, label: create(typed), created: true });
  const pick = (row: (typeof rows)[number] | undefined) =>
    row && !row.disabled && answer({ value: row.value, created: row.created });
  const { at, setCursor, onKeyDown } = useListCursor(rows.length, (index) => pick(rows[index]));

  useEffect(() => {
    list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [at]);

  const nothingToPick = () => {
    if (error) return errorMessage(error);
    if (!data) return t("Loading…");
    return typed ? t("Nothing matches “{query}”.", { query: typed }) : empty;
  };

  return (
    <>
      <label className="flex h-12 shrink-0 items-center gap-2.5 border-b border-input px-4 text-muted-foreground">
        <Search size={ICON.sm} />
        <Input
          variant="ghost"
          autoFocus
          aria-label={title}
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setCursor(0);
          }}
          onKeyDown={onKeyDown}
          placeholder={placeholder}
          className="text-base"
        />
      </label>
      <p className="m-0 px-4 pt-3 pb-1 text-xs font-medium text-muted-foreground">{title}</p>
      <div
        ref={list}
        role="listbox"
        aria-label={title}
        className="max-h-90 min-h-0 overflow-y-auto p-1.5 pt-0.5"
      >
        <AnimatePresence initial={false}>
          {rows.length === 0 && (
            <Row key="none">
              <p
                role={error ? "alert" : "status"}
                className={cn(
                  "m-0 px-2.5 py-2 text-sm",
                  error ? "text-status-stopped" : "text-muted-foreground",
                )}
              >
                {nothingToPick()}
              </p>
            </Row>
          )}
          {rows.map((row, index) => (
            <Row key={row.created ? "create" : row.value}>
              <button
                type="button"
                role="option"
                aria-selected={index === at}
                disabled={row.disabled}
                title={row.label}
                onMouseEnter={() => setCursor(index)}
                onClick={() => pick(row)}
                className="relative flex h-9 w-full items-center gap-2.5 rounded-md px-2.5 text-left disabled:opacity-50"
              >
                {index === at && (
                  <motion.span
                    layoutId="ask-selection"
                    transition={glide}
                    className="absolute inset-0 rounded-md bg-active"
                  />
                )}
                {row.created && <Plus size={ICON.sm} className="relative shrink-0 text-foreground-subtle" />}
                <span className="relative min-w-0 truncate text-sm text-foreground">{row.label}</span>
                <span className="relative ml-auto max-w-1/2 shrink-0 truncate pl-3 text-xs text-muted-foreground">
                  {row.hint}
                </span>
              </button>
            </Row>
          ))}
        </AnimatePresence>
      </div>
    </>
  );
}
