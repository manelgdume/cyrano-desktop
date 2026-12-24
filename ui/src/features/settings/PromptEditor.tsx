import { Braces, ChevronDown, RotateCcw } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { t } from "@/app/i18n";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenuButton, DropdownMenuItem } from "@/components/ui/dropdown-menu";
import { Textarea } from "@/components/ui/textarea";
import type { PromptVariable } from "@/ipc/api";
import { AUTOSAVE_MS } from "@/lib/autosave";
import { ICON } from "@/lib/icons";
import { isSaveKey } from "@/lib/keyboard";

/** The mode's prompt: the editor, which saves as you type, and its variables (in a menu). */
export function PromptEditor({
  modeSwitch,
  saved,
  defaultPrompt,
  variables,
  saving,
  onSave,
}: {
  modeSwitch: ReactNode;
  saved: string | null;
  defaultPrompt: string;
  variables: PromptVariable[];
  saving: boolean;
  onSave: (prompt: string | null) => void;
}) {
  const textarea = useRef<HTMLTextAreaElement>(null);
  const { draft, setDraft, blank, unsaved, save } = usePromptDraft(saved ?? defaultPrompt, onSave);

  const reset = () => {
    setDraft(defaultPrompt);
    onSave(null);
  };

  /** Puts the variable where the cursor was, or over the selection. */
  const insert = (placeholder: string) => {
    const start = textarea.current?.selectionStart ?? draft.length;
    const end = textarea.current?.selectionEnd ?? draft.length;
    setDraft(draft.slice(0, start) + placeholder + draft.slice(end));
    requestAnimationFrame(() => {
      const cursor = start + placeholder.length;
      textarea.current?.focus();
      textarea.current?.setSelectionRange(cursor, cursor);
    });
  };

  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center justify-between gap-2">
        {modeSwitch}
        <VariablesMenu variables={variables} onPick={insert} />
      </div>

      <Textarea
        ref={textarea}
        aria-label={t("System prompt")}
        value={draft}
        spellCheck={false}
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={(event) => {
          if (isSaveKey(event)) {
            event.preventDefault();
            save();
          }
        }}
        className="field-sizing-content max-h-160 min-h-40 resize-y bg-panel px-4 py-3 font-mono text-xs leading-relaxed text-foreground-soft"
      />

      <div className="flex min-h-7 flex-wrap items-center justify-between gap-2">
        <span className="flex min-w-0 items-center gap-2 text-xs text-muted-foreground">
          {saved !== null && <Badge>{t("Edited")}</Badge>}
          <PromptHint blank={blank} unknown={unknownVariables(draft, variables)} />
        </span>
        <span className="flex items-center gap-2">
          <span role="status" className="text-xs text-foreground-faint">
            {unsaved || saving ? t("Saving…") : saved !== null && t("Saved")}
          </span>
          {draft !== defaultPrompt && (
            <Button variant="ghost" size="xs" onClick={reset} disabled={saving}>
              <RotateCcw size={ICON.xs} /> {t("Reset to default")}
            </Button>
          )}
        </span>
      </div>
    </div>
  );
}

/** The text of the prompt, which starts as `saved` and saves itself shortly after typing stops. A
 *  blank one is not saved: it would mean the default, and the user is likely about to type a new
 *  one. */
function usePromptDraft(saved: string, onSave: (prompt: string) => void) {
  const [draft, setDraft] = useState(saved);
  const blank = draft.trim() === "";
  const unsaved = draft !== saved && !blank;

  useEffect(() => {
    if (!unsaved) return;
    const timer = setTimeout(() => onSave(draft), AUTOSAVE_MS);
    return () => clearTimeout(timer);
  }, [draft, unsaved, onSave]);

  const save = () => {
    if (unsaved) onSave(draft);
  };
  // What is still unsaved when the editor goes away (another mode, or the dialog closes).
  const latestSave = useRef(save);
  useEffect(() => {
    latestSave.current = save;
  });
  useEffect(() => () => latestSave.current(), []);

  return { draft, setDraft, blank, unsaved, save };
}

function VariablesMenu({
  variables,
  onPick,
}: {
  variables: PromptVariable[];
  onPick: (placeholder: string) => void;
}) {
  return (
    <DropdownMenuButton
      label={t("Variables")}
      className="w-96"
      trigger={
        <>
          <Braces size={ICON.xs} /> {t("Variables")} <ChevronDown size={ICON.xs} />
        </>
      }
    >
      {(close) =>
        variables.map(({ placeholder, description }) => (
          <DropdownMenuItem
            key={placeholder}
            onSelect={() => {
              onPick(placeholder);
              close();
            }}
            className="h-auto items-start py-1.5"
          >
            <span className="flex flex-col gap-0.5">
              <span className="font-mono text-xs">{placeholder}</span>
              <span className="text-xs text-muted-foreground">{t(description)}</span>
            </span>
          </DropdownMenuItem>
        ))
      }
    </DropdownMenuButton>
  );
}

/** What is odd about the prompt, or how it is saved. */
function PromptHint({ blank, unknown }: { blank: boolean; unknown: string[] }) {
  if (unknown.length > 0)
    return (
      <span className="text-status-waiting">
        {t("Not a variable, so it stays as written:")} {unknown.join(", ")}
      </span>
    );
  if (blank) return <span className="text-status-waiting">{t("An empty prompt is not saved.")}</span>;
  return t("Saves as you type. Variables are filled in when a session starts.");
}

/** `{{names}}` in a prompt that no variable fills in: they reach the model as written. */
function unknownVariables(prompt: string, variables: PromptVariable[]): string[] {
  const known = new Set(variables.map((variable) => variable.placeholder));
  return [...new Set(prompt.match(/\{\{[^{}]*\}\}/g) ?? [])].filter((name) => !known.has(name));
}
