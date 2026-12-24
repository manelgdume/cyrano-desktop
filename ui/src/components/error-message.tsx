import { errorMessage } from "@/ipc/api";
import { Collapse } from "@/lib/motion";
import { cn } from "@/lib/utils";

/** A failed command's message, folding open under what failed; nothing when `error` is empty. */
export function ErrorMessage({ error, className }: { error: unknown; className?: string }) {
  return (
    <Collapse open={!!error}>
      <p role="alert" className={cn("m-0 text-sm text-status-stopped", className)}>
        {error ? errorMessage(error) : null}
      </p>
    </Collapse>
  );
}
