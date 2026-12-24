import { clsx, type ClassValue } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

// tailwind-merge has to know the scales styles.css adds, or it can't tell which classes clash.
const twMerge = extendTailwindMerge({
  extend: {
    theme: {
      text: ["2xs", "title", "display"],
      shadow: ["raised", "popover", "dialog"],
      container: ["thread", "page", "form", "dialog", "dialog-lg", "command"],
      leading: ["prose"],
    },
  },
});

/** Joins class names, letting later Tailwind classes override earlier ones. */
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}
