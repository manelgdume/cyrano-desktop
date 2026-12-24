import { vi } from "vitest";

export const notes = () => new File(["# Notes"], "notes.md", { type: "text/markdown" });
export const photo = () => new File(["png"], "login.png", { type: "image/png" });

/** jsdom decodes no pictures: from here on in the file, every one is this big. */
export function decodeImagesAs(width: number, height: number) {
  class DecodedImage {
    naturalWidth = width;
    naturalHeight = height;
    onload: (() => void) | null = null;
    set src(_: string) {
      queueMicrotask(() => this.onload?.());
    }
  }
  vi.stubGlobal("Image", DecodedImage);
}
