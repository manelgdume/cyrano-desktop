import { Fragment, type ReactNode } from "react";
import { cn } from "@/lib/utils";

/**
 * Small Markdown subset for agent replies: paragraphs, fenced code, bullet and numbered lists,
 * headings, `inline code`, **bold** and links as text. Built from React elements, never HTML.
 */
export function Markdown({ text, className }: { text: string; className?: string }) {
  return <div className={cn("flex flex-col gap-2.5 text-foreground-soft", className)}>{blocks(text)}</div>;
}

function blocks(text: string): ReactNode[] {
  const nodes: ReactNode[] = [];
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  let at = 0;
  let key = 0;
  while (at < lines.length) {
    const line = lines[at]!;
    const fence = line.match(/^\s*```(\S*)/);
    if (fence) {
      const body: string[] = [];
      at++;
      while (at < lines.length && !/^\s*```/.test(lines[at]!)) body.push(lines[at++]!);
      at++;
      nodes.push(
        <pre
          key={key++}
          className="m-0 overflow-x-auto rounded-lg border border-border bg-muted px-3.5 py-2.5 font-mono text-xs leading-5 text-foreground-dim"
        >
          {body.join("\n")}
        </pre>,
      );
      continue;
    }
    if (!line.trim()) {
      at++;
      continue;
    }
    const heading = line.match(/^(#{1,4})\s+(.*)/);
    if (heading) {
      nodes.push(
        <p key={key++} className="m-0 font-semibold text-foreground">
          {inline(heading[2]!)}
        </p>,
      );
      at++;
      continue;
    }
    if (/^\s*([-*]|\d+[.)])\s+/.test(line)) {
      const ordered = /^\s*\d+[.)]/.test(line);
      const items: string[] = [];
      while (at < lines.length && /^\s*([-*]|\d+[.)])\s+/.test(lines[at]!)) {
        items.push(lines[at]!.replace(/^\s*([-*]|\d+[.)])\s+/, ""));
        at++;
      }
      const List = ordered ? "ol" : "ul";
      nodes.push(
        <List
          key={key++}
          className={cn("m-0 flex flex-col gap-1 pl-5", ordered ? "list-decimal" : "list-disc")}
        >
          {items.map((item, index) => (
            <li key={index}>{inline(item)}</li>
          ))}
        </List>,
      );
      continue;
    }
    const paragraph: string[] = [];
    while (
      at < lines.length &&
      lines[at]!.trim() &&
      !/^\s*```/.test(lines[at]!) &&
      !/^\s*([-*]|\d+[.)])\s+/.test(lines[at]!)
    ) {
      paragraph.push(lines[at++]!);
    }
    nodes.push(
      <p key={key++} className="m-0 whitespace-pre-wrap">
        {inline(paragraph.join("\n"))}
      </p>,
    );
  }
  return nodes;
}

function inline(text: string): ReactNode {
  const parts = text.split(/(`[^`]+`|\*\*[^*]+\*\*)/g);
  return parts.map((part, index) => {
    if (part.startsWith("`") && part.endsWith("`") && part.length > 2) {
      return (
        <code key={index} className="rounded bg-accent px-1.25 py-px font-mono text-xs">
          {part.slice(1, -1)}
        </code>
      );
    }
    if (part.startsWith("**") && part.endsWith("**") && part.length > 4) {
      return (
        <strong key={index} className="font-semibold text-foreground">
          {part.slice(2, -2)}
        </strong>
      );
    }
    return <Fragment key={index}>{part}</Fragment>;
  });
}
