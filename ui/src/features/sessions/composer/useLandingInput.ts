import { useEffect, useRef } from "react";
import { t } from "@/app/i18n";
import type { Starter } from "../Starters";
import type { Drafts } from "./useDrafts";
import type { SessionOptions } from "./useSessionOptions";

/** The input on the landing: ready to write in as it comes, or filled in with an idea. */
export function useLandingInput(landing: boolean, drafts: Drafts, options: SessionOptions) {
  const input = useRef<HTMLTextAreaElement>(null);
  useEffect(() => {
    if (landing) input.current?.focus();
  }, [landing]);

  const pickStarter = ({ mode, prompt }: Starter) => {
    options.pickMode(mode);
    drafts.update(drafts.key, { text: t(prompt) });
    input.current?.focus();
  };
  return { input, pickStarter };
}
