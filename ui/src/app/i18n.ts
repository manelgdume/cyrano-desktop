// Tiny gettext-style translation: English text is the key. The shell remounts when the
// language changes (see App.tsx), so plain `t()` calls pick up the new language.
import { createElement, Fragment, type ReactNode } from "react";
import { ES } from "./i18n.es";

let current = "en";

export function setLanguage(next: string | undefined) {
  current = next === "es" ? "es" : "en";
  document.documentElement.lang = current;
}

export function language() {
  return current;
}

/**
 * Marks text kept in a constant as translatable; it stays English until rendered through
 * `t()`. (A constant is built once, before the language is known.)
 */
export function msg(text: string): string {
  return text;
}

/** Translates `text`; `{name}` placeholders are filled from `vars`. */
export function t(text: string, vars?: Record<string, string | number>): string {
  let filled = current === "es" ? (ES[text] ?? text) : text;
  if (vars)
    for (const [name, value] of Object.entries(vars)) filled = filled.replaceAll(`{${name}}`, String(value));
  return filled;
}

/**
 * Like `t`, for a sentence with elements in it (a highlighted name, a link): the whole
 * sentence is one key, so a translation can move them; `{name}` takes any node.
 */
export function tx(text: string, parts: Record<string, ReactNode>): ReactNode {
  const sentence = current === "es" ? (ES[text] ?? text) : text;
  return sentence.split(/(\{\w+\})/).map((piece, index) => {
    const name = /^\{(\w+)\}$/.exec(piece)?.[1];
    return name !== undefined && name in parts ? createElement(Fragment, { key: index }, parts[name]) : piece;
  });
}
