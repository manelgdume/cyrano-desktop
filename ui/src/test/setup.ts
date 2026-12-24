import "@testing-library/jest-dom/vitest";
import { configure } from "@testing-library/react";
import { open } from "@tauri-apps/plugin-dialog";
import { MotionGlobalConfig } from "motion/react";
import { createElement } from "react";
import { beforeEach, vi } from "vitest";
import type { Terminal } from "@/ipc/api";
import { setLanguage } from "@/app/i18n";
import { useAsk } from "@/stores/ask";
import { useConfirm } from "@/stores/confirm";
import { useLive } from "@/stores/live";
import { useUi } from "@/stores/ui";
import { backend, startBackend } from "./backend";

vi.mock("@/ipc/bindings", () => ({
  commands: new Proxy(
    {},
    {
      get:
        (_commands, name: string) =>
        (...args: never[]) =>
          backend.commands[name]!(...args),
    },
  ),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(async () => null) }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn(), revealItemInDir: vi.fn() }));
// xterm.js needs a real browser; a stand-in shows which terminal is mounted.
vi.mock("@/features/terminal/TerminalView", () => ({
  TerminalView: ({ terminal }: { terminal: Terminal }) =>
    createElement("div", { role: "application", "aria-label": `Terminal ${terminal.title}` }),
}));

// Every test starts like the app the first time it opens.
beforeEach(() => {
  vi.mocked(open).mockReset();
  useUi.setState(useUi.getInitialState(), true);
  useLive.setState(useLive.getInitialState(), true);
  useAsk.setState(useAsk.getInitialState(), true);
  useConfirm.setState(useConfirm.getInitialState(), true);
  localStorage.clear();
  setLanguage("en");
  startBackend();
});

// How long `findBy…` and `waitFor` look before they give up. With every test file at once a
// screen can take over a second to come up, the time they have by default.
configure({ asyncUtilTimeout: 5_000 });

// Animations finish at once in tests, so exits do not keep elements in the DOM.
MotionGlobalConfig.skipAnimations = true;

// jsdom has no scrollIntoView. In Chromium it gives a promise, which an effect must not return.
Element.prototype.scrollIntoView = () => Promise.resolve() as unknown as void;
