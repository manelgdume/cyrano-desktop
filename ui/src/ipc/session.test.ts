import { lastRun, overview, session, toStored } from "@/test/fakeBackend";
import { toSession, withRun, withStored } from "./session";

const early = "2026-01-01T00:00:00Z";
const late = "2026-01-02T00:00:00Z";

test("a session without runs is new", () => {
  const stored = toStored(session({ id: "s1" }));

  expect(toSession({ session: stored, lastRun: null })).toEqual({
    ...stored,
    status: "new",
    end: null,
    contextTokens: 0,
  });
});

test("a session is as its last run is", () => {
  const listed = session({ id: "s1", status: "done", end: { type: "ready_for_review" }, contextTokens: 900 });

  expect(toSession(overview(listed))).toEqual(listed);
});

test("a session was last used when it or its run last changed", () => {
  const before = session({ id: "s1", status: "running", updatedAt: early });
  const after = { ...before, updatedAt: late };

  expect(withRun(before, lastRun(after)).updatedAt).toBe(late);
  expect(withRun(after, lastRun(before)).updatedAt).toBe(late);
});

test("a session that is saved keeps how its run is", () => {
  const listed = session({ id: "s1", status: "running", contextTokens: 900 });
  const renamed = toStored({ ...listed, title: "Fix login" });

  expect(withStored(renamed, listed)).toEqual({ ...listed, title: "Fix login" });
  expect(withStored(renamed, undefined)).toMatchObject({ title: "Fix login", status: "new" });
});
