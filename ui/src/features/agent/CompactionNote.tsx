import { FoldVertical } from "lucide-react";
import { useState } from "react";
import { t } from "@/app/i18n";
import { ICON } from "@/lib/icons";
import { Disclosure } from "./Disclosure";
import { Markdown } from "./Markdown";

/** Where the conversation got too long for the model. It unfolds to what the model has of it. */
export function CompactionNote({ summary }: { summary: string }) {
  const [open, setOpen] = useState(false);
  return (
    <Disclosure
      open={open}
      onToggle={() => setOpen((wasOpen) => !wasOpen)}
      summary={
        <>
          <FoldVertical size={ICON.sm} aria-hidden className="shrink-0" />
          {t("Earlier conversation summarized")}
        </>
      }
    >
      <div className="max-h-120 overflow-y-auto text-sm">
        <Markdown text={summary} />
      </div>
    </Disclosure>
  );
}
