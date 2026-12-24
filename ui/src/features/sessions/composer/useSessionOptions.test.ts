import { act, waitFor } from "@testing-library/react";
import type { Session, SessionChanges } from "@/ipc/api";
import { backend, sent, startBackend } from "@/test/backend";
import { project, session } from "@/test/fakeBackend";
import { renderHookWithQuery } from "@/test/render";
import { useSessionOptions, type SessionOptions } from "./useSessionOptions";

const agent = () => session({ id: "s1", model: "a/b", effort: "low", compactAt: 50_000 });

function options(target: Session) {
  startBackend({ projects: [project("p1", "api")], sessions: [target] });
  return renderHookWithQuery(() => useSessionOptions(target)).result;
}

test.each<[string, (options: SessionOptions) => void, SessionChanges, Partial<Session>]>([
  [
    "a model",
    ({ pickModel }) => pickModel("x/y"),
    { model: { type: "set", value: "x/y" } },
    { model: "x/y" },
  ],
  [
    "an effort",
    ({ pickEffort }) => pickEffort("max"),
    { effort: { type: "set", value: "max" } },
    { effort: "max" },
  ],
  [
    "a compaction",
    ({ pickCompact }) => pickCompact(200_000),
    { compactAt: { type: "set", value: 200_000 } },
    { compactAt: 200_000 },
  ],
  ["fast mode", ({ pickFast }) => pickFast(true), { fast: true }, { fast: true }],
  ["the default model", ({ pickModel }) => pickModel(null), { model: { type: "reset" } }, { model: null }],
  [
    "the default effort",
    ({ pickEffort }) => pickEffort(null),
    { effort: { type: "reset" } },
    { effort: null },
  ],
  [
    "the whole window",
    ({ pickCompact }) => pickCompact(null),
    { compactAt: { type: "reset" } },
    { compactAt: null },
  ],
])("picking %s changes only that in the session", async (_what, pick, changes, stored) => {
  const target = agent();
  const { current } = options(target);

  act(() => pick(current));

  await waitFor(() => expect(sent("updateSessionCommand")).toEqual([{ sessionId: "s1", ...changes }]));
  await waitFor(() => expect(backend.sessions).toEqual([{ ...agent(), ...stored }]));
});
