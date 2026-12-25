import type { Block, Message } from "@/ipc/api";
import { prompt, reply, toolUse } from "@/test/fakeBackend";
import { feedItems } from "./feedItems";

const results: Extract<Block, { type: "tool_result" }> = {
  type: "tool_result",
  toolUseId: "a",
  content: "ok",
  isError: false,
  attachments: [],
};

test("small calls in a row share a line, across messages with nothing but their results", () => {
  const messages = [
    prompt("m1", "Fix it"),
    reply("m2", toolUse("a", "read_file"), toolUse("b", "grep")),
    prompt("m3", results),
    reply("m4", toolUse("c", "list_dir"), toolUse("d", "bash"), toolUse("e", "read_file")),
  ];

  const shown = feedItems("s1", messages, []).map((item) =>
    item.type === "tools" ? item.calls.map((call) => call.id).join("+") : item.type,
  );

  expect(shown).toEqual(["prompt", "a+b+c", "tool", "e"]);
});

test.each<[string, Message[], string]>([
  ["is open", [], "open"],
  ["is open when only results came after it", [prompt("m3", results)], "open"],
  ["is settled once something is asked", [prompt("m3", "Go on")], "settled"],
])("the newest plan %s, and it replaces the others", (_what, after, expected) => {
  const plans = [reply("m1", toolUse("p1", "present_plan")), reply("m2", toolUse("p2", "present_plan"))];

  const states = feedItems("s1", [...plans, ...after], []).flatMap((item) =>
    item.type === "plan" ? [item.state] : [],
  );

  expect(states).toEqual(["replaced", expected]);
});

test("blank text shows nothing", () => {
  const messages = [reply("m1", " ", "Done")];

  expect(feedItems("s1", messages, [])).toEqual([{ type: "text", key: "m1-1", text: "Done" }]);
});

test("a call has the pictures that came with its result", () => {
  const image = { id: "i1", name: "login.png", kind: "image", mediaType: "image/png", size: 3 } as const;
  const messages = [
    reply("m1", toolUse("a", "read_file"), toolUse("b", "read_file")),
    prompt("m2", { ...results, attachments: [image] }),
  ];

  const [item] = feedItems("s1", messages, []);

  expect(item?.type === "tools" && item.calls.map((call) => call.images)).toEqual([[image], undefined]);
});
