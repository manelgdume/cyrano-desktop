import type { KeyboardEvent } from "react";

/** Ctrl+S, or ⌘S on macOS. */
export const isSaveKey = (event: KeyboardEvent) => event.key === "s" && (event.ctrlKey || event.metaKey);

/** Ctrl+Enter, or ⌘Enter on macOS. */
export const isCommitKey = (event: KeyboardEvent) =>
  event.key === "Enter" && (event.ctrlKey || event.metaKey);

/** Enter in a prompt: Shift+Enter is a new line, and an input method uses Enter to pick a word. */
export const isSendKey = (event: KeyboardEvent) =>
  event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing;
