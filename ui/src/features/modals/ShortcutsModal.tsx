import { Dialog, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Kbd } from "@/components/ui/kbd";
import { useUi } from "@/stores/ui";
import { t, msg } from "@/app/i18n";

const MOD = typeof navigator !== "undefined" && /Mac/.test(navigator.platform) ? "⌘" : "Ctrl";

export const SHORTCUTS: [string, string][] = [
  [`${MOD} K`, msg("Search sessions and commands")],
  [`${MOD} N`, msg("New agent")],
  ["Ctrl `", msg("New terminal")],
  [`${MOD} B`, msg("Toggle the projects sidebar")],
  [`${MOD} J`, msg("Toggle the changes panel")],
  [`${MOD} ,`, msg("Settings")],
  [`${MOD} /`, msg("Keyboard shortcuts")],
  ["Enter", msg("Send the prompt")],
  ["Shift Enter", msg("New line in the prompt")],
  [`${MOD} Enter`, msg("Commit (in the commit message)")],
  [`${MOD} S`, msg("Save the file being edited")],
  ["Esc", msg("Close menus and dialogs")],
];

export function ShortcutsModal() {
  const close = useUi((ui) => ui.openModal);
  return (
    <Dialog label={t("Keyboard shortcuts")} onClose={() => close(null)} size="sm">
      <DialogHeader>
        <DialogTitle>{t("Keyboard shortcuts")}</DialogTitle>
      </DialogHeader>
      <dl className="m-0 flex flex-col gap-px overflow-y-auto p-2">
        {SHORTCUTS.map(([keysText, what]) => (
          <div key={what} className="flex h-8 items-center justify-between rounded-md px-2.5">
            <dt className="text-foreground-dim">{t(what)}</dt>
            <dd className="m-0 flex gap-1">
              {keysText.split(" ").map((key) => (
                <Kbd key={key} boxed>
                  {key}
                </Kbd>
              ))}
            </dd>
          </div>
        ))}
      </dl>
    </Dialog>
  );
}
