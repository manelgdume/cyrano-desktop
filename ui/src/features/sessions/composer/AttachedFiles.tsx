import { t } from "@/app/i18n";
import { FileChip, ImageChip } from "@/features/attachments/FileChip";
import { sendsFrames } from "@/features/attachments/files";
import { dataUrl, type DraftFile } from "@/lib/attachments";
import type { ModelInputs } from "@/ipc/api";
import { AnimatePresence, Collapse, motion, pop } from "@/lib/motion";

/** The files that go with the message, over it. */
export function AttachedFiles({
  files,
  unreadable,
  inputs,
  onRemove,
}: {
  files: DraftFile[];
  /** Those the model can't read. */
  unreadable: DraftFile[];
  /** What the model can read. */
  inputs?: ModelInputs;
  onRemove: (id: string) => void;
}) {
  return (
    <Collapse open={files.length > 0}>
      <ul aria-label={t("Attached files")} className="m-0 flex list-none flex-wrap gap-2 px-4 pt-3.5 pb-0">
        <AnimatePresence initial={false}>
          {files.map((file) => {
            const chip = {
              name: file.name,
              invalid: unreadable.includes(file),
              onRemove: () => onRemove(file.id),
            };
            return (
              <motion.li key={file.id} layout {...pop} className="max-w-full">
                {file.kind === "image" ? (
                  <ImageChip {...chip} src={dataUrl(file)} />
                ) : (
                  <FileChip
                    {...chip}
                    kind={file.kind}
                    size={file.size}
                    note={sendsFrames(inputs, file.kind) ? t("sent as frames") : undefined}
                  />
                )}
              </motion.li>
            );
          })}
        </AnimatePresence>
      </ul>
    </Collapse>
  );
}
