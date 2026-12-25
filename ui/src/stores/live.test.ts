import { afterEach, beforeEach, vi } from "vitest";
import { useLive } from "./live";

const live = useLive.getState;

beforeEach(() => void vi.useFakeTimers({ now: 1000 }));
afterEach(() => void vi.useRealTimers());

test("what is written adds up, apart from what is thought", () => {
  live().appendDelta("s1", "thinking", "Hm");
  vi.setSystemTime(5000);
  live().appendDelta("s1", "thinking", "m");
  live().appendDelta("s1", "text", "Hel");
  live().appendDelta("s1", "text", "lo");
  live().appendDelta("s2", "text", "Bye");

  expect(live().streams).toEqual({
    s1: { text: "Hello", thinking: "Hmm", thinkingSince: 1000 },
    s2: { text: "Bye", thinking: "", thinkingSince: null },
  });
});

test("a stream is cleared without touching the others", () => {
  live().appendDelta("s1", "text", "Hello");
  live().appendDelta("s2", "text", "Bye");

  live().clearStream("s1");

  expect(Object.keys(live().streams)).toEqual(["s2"]);
});

test("what an agent does takes the place of the reply it lost, until it writes again", () => {
  live().appendDelta("s1", "text", "Half a rep");
  live().setActivity("s1", { type: "compacting" });
  expect(live().streams).toEqual({});
  expect(live().activities).toEqual({ s1: { type: "compacting" } });

  live().appendDelta("s1", "text", "Hello");

  expect(live().activities).toEqual({});
});

test("a draft is there until it is taken", () => {
  live().putDraft("s1", "Fix it", []);
  expect(live().drafts).toEqual({ s1: { text: "Fix it", files: [] } });

  live().takeDraft("s1");

  expect(live().drafts).toEqual({});
});

test("a terminal that ended keeps its code, even an unknown one, until it is reopened", () => {
  live().setExited("t1", 0);
  live().setExited("t2", null);
  expect(live().exited).toEqual({ t1: 0, t2: null });

  live().setExited("t2", undefined);

  expect(live().exited).toEqual({ t1: 0 });
});
