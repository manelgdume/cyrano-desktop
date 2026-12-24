import { vi } from "vitest";
import { opus } from "@/test/fakeBackend";
import { decodeImagesAs, photo } from "@/test/files";
import type { DraftFile, FileKind } from "@/lib/attachments";
import { readDraftFile, sendsFrames, takes, toSend } from "./files";

const NOTHING = { images: false, pdfs: false, videos: false };
const TOO_LARGE = 21 * 1024 * 1024;

test.each<[FileKind, Partial<typeof NOTHING>, boolean]>([
  ["video", { images: true }, true],
  ["video", { videos: true }, true],
  ["video", {}, false],
  ["image", { videos: true, pdfs: true }, false],
  ["pdf", { images: true }, false],
  ["document", {}, true],
])("a %s for a model with %o is taken: %s", (kind, inputs, expected) => {
  expect(takes({ ...NOTHING, ...inputs }, kind)).toBe(expected);
});

test("videos are sent as frames only to a model that sees pictures and no videos", () => {
  expect(sendsFrames({ ...NOTHING, images: true }, "video")).toBe(true);
  expect(sendsFrames({ ...NOTHING, images: true, videos: true }, "video")).toBe(false);
  expect(sendsFrames(NOTHING, "video")).toBe(false);
  expect(sendsFrames(undefined, "video")).toBe(false);
});

test.each<[string, string, FileKind, string]>([
  ["notes.md", "text/markdown", "document", "text/markdown"],
  ["Makefile", "", "document", "text/plain"],
  // Browsers take TypeScript for a video.
  ["main.ts", "video/mp2t", "document", "video/mp2t"],
  ["clip.mp4", "video/mp4", "video", "video/mp4"],
  ["paper.PDF", "", "pdf", "application/pdf"],
])("%s (%s) is read as a %s", async (name, type, kind, mediaType) => {
  const { id, ...read } = await readDraftFile(new File(["text"], name, { type }));

  expect(id).not.toBe("");
  expect(read).toEqual({ name, kind, mediaType, size: 4, data: btoa("text") });
});

test.each([
  ["a program", new File(["MZ\0"], "setup.exe"), "setup.exe can't be attached"],
  ["an empty file", new File([], "empty.txt"), "empty.txt can't be attached"],
  ["one too large", new File([new Uint8Array(TOO_LARGE)], "big.log"), "too large: the limit is 20 MB"],
])("%s is refused", async (_what, file, message) => {
  await expect(readDraftFile(file)).rejects.toThrow(message);
});

test("an Office document is not taken for a program", async () => {
  const read = await readDraftFile(new File(["PK\0"], "budget.xlsx"));

  expect(read).toMatchObject({ name: "budget.xlsx", kind: "document" });
});

test("a picture some model would refuse for its size is scaled down", async () => {
  decodeImagesAs(5152, 100);
  const drawImage = vi.fn();
  const canvas = HTMLCanvasElement.prototype;
  vi.spyOn(canvas, "getContext").mockReturnValue({ drawImage } as never);
  vi.spyOn(canvas, "toDataURL").mockReturnValue(`data:image/png;base64,${btoa("small")}`);

  const read = await readDraftFile(photo());

  expect(drawImage).toHaveBeenCalledWith(expect.anything(), 0, 0, 2576, 50);
  expect(read).toMatchObject({ kind: "image", data: btoa("small"), size: 5 });
});

test("files are sent with only their name and contents", async () => {
  const file: DraftFile = {
    id: "f1",
    name: "a.txt",
    kind: "document",
    mediaType: "text/plain",
    size: 1,
    data: "YQ==",
  };

  expect(await toSend([file], opus.inputs)).toEqual([{ name: "a.txt", data: "YQ==" }]);
});
