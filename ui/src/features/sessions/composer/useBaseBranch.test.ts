import { act, waitFor } from "@testing-library/react";
import type { Session } from "@/ipc/api";
import { backend, sent, startBackend } from "@/test/backend";
import { project, session } from "@/test/fakeBackend";
import { renderHookWithQuery } from "@/test/render";
import { useBaseBranch } from "./useBaseBranch";

const api = project("p1", "api");
const main = { name: "main", current: true, remote: false };

function baseBranch(target?: Session) {
  startBackend({ projects: [api], sessions: target ? [target] : [], branches: [main] });
  return renderHookWithQuery(() => useBaseBranch(target, api)).result;
}

test("a branch picked is set in the session", async () => {
  const branch = baseBranch(session({ id: "s1", baseBranch: "dev" }));

  act(() => branch.current.pick("release"));

  await waitFor(() => expect(backend.sessions[0]!.baseBranch).toBe("release"));
  expect(sent("updateSessionCommand")).toEqual([
    { sessionId: "s1", baseBranch: { type: "set", value: "release" } },
  ]);
});

test("the checked-out branch resets the session's", async () => {
  const branch = baseBranch(session({ id: "s1", baseBranch: "dev" }));

  act(() => branch.current.pick(null));

  await waitFor(() => expect(backend.sessions[0]!.baseBranch).toBeNull());
  expect(sent("updateSessionCommand")).toEqual([{ sessionId: "s1", baseBranch: { type: "reset" } }]);
});

test("on the landing the branch is kept for the session it creates", async () => {
  const branch = baseBranch();
  await waitFor(() => expect(branch.current.choices).toEqual([main]));

  act(() => branch.current.pick("release"));

  expect(branch.current).toMatchObject({ value: "release", forNewSession: "release" });
  expect(sent("updateSessionCommand")).toEqual([]);
});

test("a session with a worktree can't change its branch", async () => {
  const branch = baseBranch(session({ id: "s1", worktreePath: "/wt/s1" }));

  await waitFor(() => expect(sent("getSettingsCommand")).toHaveLength(1));

  expect(branch.current.choices).toEqual([]);
  expect(sent("listBranchesCommand")).toEqual([]);
});
