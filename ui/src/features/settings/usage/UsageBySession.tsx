import { useState } from "react";
import { t } from "@/app/i18n";
import { useSessions } from "@/app/queries/sessions";
import { Button } from "@/components/ui/button";
import { Item, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "@/components/ui/item";
import type { SessionUsage } from "@/ipc/api";
import { useUi } from "@/stores/ui";
import { costLabel, missingLabel } from "./cost";

/** Sessions shown before "Show all". */
const FOLDED = 10;

/** Each session with what its subagents spent too, and the deleted ones in a single line. */
export function UsageBySession({ sessions }: { sessions: SessionUsage[] }) {
  const [isOpen, setOpen] = useState(false);
  const shown = isOpen ? sessions : sessions.slice(0, FOLDED);
  return (
    <div className="mt-2 flex flex-col gap-2">
      <h4 className="m-0 text-sm font-medium">{t("By session")}</h4>
      <ItemGroup aria-label={t("By session")}>
        {shown.map((usage) => (
          <SessionRow key={usage.session?.id ?? "deleted"} usage={usage} />
        ))}
      </ItemGroup>
      {shown.length < sessions.length && (
        <Button variant="ghost" size="sm" onClick={() => setOpen(true)} className="self-start">
          {t("Show all {count}", { count: sessions.length })}
        </Button>
      )}
    </div>
  );
}

function SessionRow({ usage: { session, total } }: { usage: SessionUsage }) {
  const openSession = useUi((ui) => ui.openSession);
  const openModal = useUi((ui) => ui.openModal);
  // The archived ones are not in the list, and cannot be opened.
  const canOpen = useSessions().data?.some((other) => other.id === session?.id);
  const details = [session?.project, missingLabel(total)].filter(Boolean).join(" · ");
  return (
    <Item className="py-2.5">
      <ItemContent>
        <ItemTitle className="truncate">
          {session && canOpen ? (
            <button
              type="button"
              className="max-w-full truncate text-left hover:underline"
              onClick={() => {
                openSession(session.id);
                openModal(null);
              }}
            >
              {session.title}
            </button>
          ) : (
            (session?.title ?? t("Deleted sessions"))
          )}
        </ItemTitle>
        {details && <ItemDescription className="truncate">{details}</ItemDescription>}
      </ItemContent>
      <span className="shrink-0 tabular-nums">{costLabel(total)}</span>
    </Item>
  );
}
