import { render } from "@testing-library/react";
import { Markdown } from "./Markdown";

/** The elements written for `text`, without their classes. */
function written(text: string) {
  const { container } = render(<Markdown text={text} />);
  return container.firstElementChild!.innerHTML.replace(/ class="[^"]*"/g, "");
}

test.each([
  ["a paragraph per blank line", "One\ntwo\n\nthree", "<p>One\ntwo</p><p>three</p>"],
  ["Windows line ends", "One\r\n\r\ntwo", "<p>One</p><p>two</p>"],
  ["code and bold", "Run `pnpm **x**` **now**", "<p>Run <code>pnpm **x**</code> <strong>now</strong></p>"],
  ["marks left open", "2 ** 3 and `", "<p>2 ** 3 and `</p>"],
  ["a heading", "## The `api`", "<p>The <code>api</code></p>"],
  ["bullets", "Do:\n- one\n* **two**", "<p>Do:</p><ul><li>one</li><li><strong>two</strong></li></ul>"],
  ["numbers", "1. one\n2) two", "<ol><li>one</li><li>two</li></ol>"],
  ["fenced code, as it is", "```ts\n- a\n\n**b**\n```\nEnd", "<pre>- a\n\n**b**</pre><p>End</p>"],
  ["a fence still being written", "```\nlet x", "<pre>let x</pre>"],
  ["HTML, as text", "<b>no</b>", "<p>&lt;b&gt;no&lt;/b&gt;</p>"],
])("it writes %s", (_what, text, expected) => {
  expect(written(text)).toBe(expected);
});
