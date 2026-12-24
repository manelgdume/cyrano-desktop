import type { Attachment } from "@/ipc/api";
import { kindOfSent } from "./attachments";

test.each<[Attachment["kind"], string, string]>([
  ["document", "application/pdf", "pdf"],
  ["document", "text/markdown", "document"],
  ["image", "image/png", "image"],
])("a sent %s of type %s counts as %s for the models", (kind, mediaType, expected) => {
  expect(kindOfSent({ id: "f1", name: "file", kind, mediaType, size: 1 })).toBe(expected);
});
