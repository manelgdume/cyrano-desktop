import { Paperclip } from "lucide-react";
import { useRef } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import { ICON } from "@/lib/icons";

/** Opens the system's file picker. */
export function AttachButton({ onPick }: { onPick: (files: File[]) => void }) {
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <input
        ref={input}
        type="file"
        multiple
        hidden
        aria-label={t("Files to attach")}
        onChange={(event) => {
          onPick([...(event.target.files ?? [])]);
          // So the same file can be picked again.
          event.target.value = "";
        }}
      />
      <Button
        size="icon"
        variant="ghost"
        aria-label={t("Attach files")}
        title={t("Attach images, documents or videos")}
        onClick={() => input.current?.click()}
        className="size-7.5 text-foreground-dim"
      >
        <Paperclip size={ICON.sm} />
      </Button>
    </>
  );
}
