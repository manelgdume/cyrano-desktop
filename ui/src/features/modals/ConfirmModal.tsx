import { TriangleAlert } from "lucide-react";
import { useCallback } from "react";
import { ConfirmDialog } from "@/components/confirm-dialog";
import { DialogDescription } from "@/components/ui/dialog";
import type { useConfirm } from "@/stores/confirm";

type Asked = NonNullable<ReturnType<typeof useConfirm.getState>["asked"]>;

/** The question put by `confirm()`. */
export function ConfirmModal({ title, body, action, answer }: Asked) {
  const cancel = useCallback(() => answer(false), [answer]);
  return (
    <ConfirmDialog
      label={title}
      title={title}
      icon={TriangleAlert}
      action={action}
      onCancel={cancel}
      onConfirm={() => answer(true)}
    >
      <DialogDescription>{body}</DialogDescription>
    </ConfirmDialog>
  );
}
