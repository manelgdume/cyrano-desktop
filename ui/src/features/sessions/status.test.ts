import type { SessionStatus } from "@/ipc/api";
import { STATUS, attentionCount, isActive } from "./status";

test("only waiting and permission sessions ask for attention", () => {
  expect(attentionCount(["new", "running", "waiting_user", "needs_permission", "done", "stopped"])).toBe(2);
});

test("a session is active while it runs, waits for a slot or asks for permission", () => {
  const active = (Object.keys(STATUS) as SessionStatus[]).filter((status) => isActive({ status }));

  expect(active.sort()).toEqual(["needs_permission", "queued", "running"]);
});

test("labels follow the mockup", () => {
  expect(STATUS.done.label).toBe("Ready for review");
  expect(STATUS.waiting_user.label).toBe("Waiting for you");
});
