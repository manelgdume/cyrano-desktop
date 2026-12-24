import type { ModelInputs } from "@/ipc/api";
import { dataUrl, type DraftFile, type FileKind } from "@/lib/attachments";
import { t } from "@/app/i18n";

/** Files one prompt can hold. */
export const MAX_FILES = 10;

const MB = 1024 * 1024;
/** The backend's limits, checked here first. */
const MAX_BYTES: Record<FileKind, number> = {
  image: 7 * MB,
  pdf: 20 * MB,
  video: 50 * MB,
  document: 20 * MB,
};
/** What every model that sees pictures takes; others are converted. */
const PLAIN_IMAGES = new Set(["image/png", "image/jpeg", "image/webp"]);
/** Larger pictures are scaled down: models do it anyway, and some refuse them. */
const MAX_SIDE = 3000;
const SCALED_SIDE = 2576;
const FRAME_SIDE = 1280;
/** Pictures a video becomes for a model that takes no video. */
const FRAMES = 8;
/** Longer than any video that fits. */
const MAX_SECONDS = 1e6;
/** Files the backend takes in one prompt. */
const MAX_SENT = 50;
const OFFICE = /\.(docx|xlsx|pptx)$/i;

function bytesOf(base64: string): number {
  const encoded = Math.floor((base64.length * 3) / 4);
  if (base64.endsWith("==")) return encoded - 2;
  return base64.endsWith("=") ? encoded - 1 : encoded;
}

function kindOf(file: File): FileKind {
  if (file.type.startsWith("image/")) return "image";
  // Browsers take TypeScript for MPEG transport streams.
  if (file.type.startsWith("video/") && !/\.[mc]?ts$/i.test(file.name)) return "video";
  if (file.type === "application/pdf" || /\.pdf$/i.test(file.name)) return "pdf";
  return "document";
}

const read = (file: Blob) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(",", 2)[1] ?? "");
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });

const loadImage = (url: string) =>
  new Promise<HTMLImageElement>((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error("undecodable image"));
    image.src = url;
  });

/** Draws a picture (or the current frame of a video) within `side` pixels. */
function draw(
  source: HTMLImageElement | HTMLVideoElement,
  width: number,
  height: number,
  side: number,
  mediaType: string,
): string {
  const scale = Math.min(1, side / Math.max(width, height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(width * scale));
  canvas.height = Math.max(1, Math.round(height * scale));
  canvas.getContext("2d")!.drawImage(source, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL(mediaType, 0.9).split(",", 2)[1]!;
}

/** The picture as it is, or converted and scaled down when some model would refuse it. */
async function prepareImage(file: DraftFile): Promise<DraftFile> {
  const image = await loadImage(dataUrl(file));
  // An SVG without a size of its own.
  const width = image.naturalWidth || SCALED_SIDE;
  const height = image.naturalHeight || SCALED_SIDE;
  if (PLAIN_IMAGES.has(file.mediaType) && Math.max(width, height) <= MAX_SIDE && file.size <= MAX_BYTES.image)
    return file;
  let mediaType = file.mediaType === "image/jpeg" ? "image/jpeg" : "image/png";
  let data = draw(image, width, height, SCALED_SIDE, mediaType);
  if (bytesOf(data) > MAX_BYTES.image) {
    mediaType = "image/jpeg";
    data = draw(image, width, height, SCALED_SIDE, mediaType);
  }
  return { ...file, mediaType, data, size: bytesOf(data) };
}

/** Reads a file the user picked, pasted or dropped. Throws an error to show when it can't be sent. */
export async function readDraftFile(file: File): Promise<DraftFile> {
  const kind = kindOf(file);
  const name = file.name || t("Pasted file");
  if (kind !== "image" && file.size > MAX_BYTES[kind]) {
    throw new Error(
      t("{name} is too large: the limit is {limit} MB.", { name, limit: MAX_BYTES[kind] / MB }),
    );
  }
  const draft: DraftFile = {
    id: crypto.randomUUID(),
    name,
    kind,
    mediaType: file.type || "text/plain",
    size: file.size,
    data: await read(file),
  };
  if (kind === "pdf") return { ...draft, mediaType: "application/pdf" };
  if (kind === "image") {
    return prepareImage(draft).catch(() => {
      throw new Error(t("{name} could not be read.", { name }));
    });
  }
  // Text has no null bytes; programs, archives and audio do.
  if (
    kind === "document" &&
    !OFFICE.test(name) &&
    (file.size === 0 || atob(draft.data.slice(0, 32_768)).includes("\0"))
  ) {
    throw new Error(
      t("{name} can't be attached: only images, videos, PDF, Office documents and text files.", { name }),
    );
  }
  return draft;
}

/** Whether the model gets the file: videos reach the ones that see pictures as frames. */
export function takes(inputs: ModelInputs, kind: FileKind): boolean {
  switch (kind) {
    case "image":
      return inputs.images;
    case "pdf":
      return inputs.pdfs;
    case "video":
      return inputs.videos || inputs.images;
    case "document":
      return true;
  }
}

export const sendsFrames = (inputs: ModelInputs | undefined, kind: FileKind) =>
  kind === "video" && !!inputs && !inputs.videos && inputs.images;

const until = (video: HTMLVideoElement, event: "loadeddata" | "seeked") =>
  new Promise<void>((resolve, reject) => {
    video.addEventListener(event, () => resolve(), { once: true });
    video.addEventListener("error", () => reject(new Error("undecodable video")), { once: true });
  });

const clock = (seconds: number) =>
  `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;

/** Pictures evenly spread over a video, named after their time in it. */
async function framesOf(file: DraftFile, count: number): Promise<{ name: string; data: string }[]> {
  const bytes = Uint8Array.from(atob(file.data), (character) => character.charCodeAt(0));
  const url = URL.createObjectURL(new Blob([bytes], { type: file.mediaType }));
  const video = document.createElement("video");
  try {
    video.muted = true;
    video.preload = "auto";
    const loaded = until(video, "loadeddata");
    video.src = url;
    await loaded;
    const seek = async (seconds: number) => {
      const seeked = until(video, "seeked");
      video.currentTime = seconds;
      await seeked;
    };
    // Screen recordings often carry no length: going past the end finds it.
    if (!Number.isFinite(video.duration)) await seek(MAX_SECONDS);
    const length = Number.isFinite(video.duration) ? video.duration : video.currentTime;
    const frames = [];
    for (let index = 0; index < count; index++) {
      const time = (length * (index + 0.5)) / count;
      await seek(time);
      frames.push({
        name: `${file.name} (${clock(time)}).jpg`,
        data: draw(video, video.videoWidth, video.videoHeight, FRAME_SIDE, "image/jpeg"),
      });
    }
    return frames;
  } catch {
    throw new Error(t("{name} could not be read.", { name: file.name }));
  } finally {
    video.removeAttribute("src");
    video.load();
    URL.revokeObjectURL(url);
  }
}

/** The files as the model gets them, ready for `sendMessageCommand`. */
export async function toSend(
  files: DraftFile[],
  inputs: ModelInputs | undefined,
): Promise<{ name: string; data: string }[]> {
  const frames = Math.min(FRAMES, Math.floor(MAX_SENT / Math.max(1, files.length)));
  const sent = [];
  for (const file of files) {
    if (sendsFrames(inputs, file.kind)) sent.push(...(await framesOf(file, frames)));
    else sent.push({ name: file.name, data: file.data });
  }
  return sent;
}
