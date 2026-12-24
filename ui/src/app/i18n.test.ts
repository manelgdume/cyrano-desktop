import { render } from "@testing-library/react";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createElement } from "react";
import ts from "typescript";
import { afterEach } from "vitest";
import { language, setLanguage, t, tx } from "./i18n";
import { ES, ES_FROM_BACKEND, ES_UI } from "./i18n.es";

afterEach(() => setLanguage("en"));

const SRC = join(dirname(fileURLToPath(import.meta.url)), "..");
const CRATES = join(SRC, "..", "..", "crates");

function files(dir: string, keep: (name: string) => boolean, skip: string[] = []): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return skip.includes(entry.name) ? [] : files(path, keep, skip);
    return keep(entry.name) ? [path] : [];
  });
}

/** Every text the UI passes to `t()`, `tx()` or `msg()` as a literal (both branches of a `?:` too). */
function keysInSource(): Set<string> {
  const keys = new Set<string>();
  const literals = (node: ts.Expression) => {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) keys.add(node.text);
    else if (ts.isConditionalExpression(node)) [node.whenTrue, node.whenFalse].forEach(literals);
    else if (ts.isParenthesizedExpression(node)) literals(node.expression);
  };
  const isSource = (name: string) =>
    /\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name) && !name.startsWith("i18n");
  for (const file of files(SRC, isSource, ["ipc", "test"])) {
    const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
    const visit = (node: ts.Node) => {
      if (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        ["t", "tx", "msg"].includes(node.expression.text)
      ) {
        const [first] = node.arguments;
        if (first) literals(first);
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
  }
  return keys;
}

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort();

const used = keysInSource();
const fromBackend = new Set(Object.keys(ES_FROM_BACKEND));

test("every text the UI shows is in Spanish", () => {
  expect([...used].filter((text) => !(text in ES))).toEqual([]);
});

test("there is no translation the UI no longer uses", () => {
  expect(Object.keys(ES).filter((text) => !used.has(text) && !fromBackend.has(text))).toEqual([]);
});

test("each text is translated in one place only", () => {
  expect(Object.keys(ES_UI).filter((text) => fromBackend.has(text))).toEqual([]);
});

test("each translation keeps the placeholders of its text", () => {
  const broken = Object.entries(ES).filter(
    ([english, spanish]) => placeholders(english).join() !== placeholders(spanish).join(),
  );

  expect(broken).toEqual([]);
});

test("the backend still sends the texts translated for it", () => {
  // Rust literals with their escapes and line continuations undone.
  const rust = files(CRATES, (name) => name.endsWith(".rs"), ["target"])
    .map((file) => readFileSync(file, "utf8"))
    .join("\n")
    .replace(/\\\r?\n\s*/g, "")
    .replace(/\\"/g, '"');

  expect([...fromBackend].filter((text) => !rust.includes(`"${text}"`))).toEqual([]);
});

test.each([
  ["es", "es", "Cancelar"],
  ["en", "en", "Cancel"],
  ["fr", "en", "Cancel"],
  [undefined, "en", "Cancel"],
])("with the language %s the app speaks %s", (chosen, spoken, cancel) => {
  setLanguage(chosen);

  expect(language()).toBe(spoken);
  expect(document.documentElement.lang).toBe(spoken);
  expect(t("Cancel")).toBe(cancel);
});

test("a text without translation stays in English, with its placeholders filled", () => {
  setLanguage("es");

  expect(t("{name} and {name}, {count} times", { name: "Ada", count: 2 })).toBe("Ada and Ada, 2 times");
});

test("a sentence takes elements in its placeholders, and leaves the ones it does not know", () => {
  const { container } = render(tx("Open {file} in {place}", { file: createElement("b", null, "a.ts") }));

  expect(container.innerHTML).toBe("Open <b>a.ts</b> in {place}");
});
