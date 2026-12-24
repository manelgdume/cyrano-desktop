import type { commands } from "@/ipc/bindings";
import { createFakeBackend, type FakeBackend } from "./fakeBackend";

type Commands = typeof commands;

/** The backend of the test that is running. It starts empty; `startBackend` fills it. */
export let backend: FakeBackend = createFakeBackend();

export function startBackend(seed?: Parameters<typeof createFakeBackend>[0]): FakeBackend {
  backend = createFakeBackend(seed);
  return backend;
}

/** What the UI sent with a command, once per call. */
export const sent = <Name extends keyof Commands>(name: Name) =>
  backend.calls
    .filter((call) => call.name === name)
    .map((call) => call.args[0] as Parameters<Commands[Name]>[0]);
