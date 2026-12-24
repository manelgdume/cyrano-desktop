import { useState } from "react";
import { t } from "@/app/i18n";
import { Button } from "@/components/ui/button";
import type { SuggestedSkill } from "@/ipc/api";
import { SuggestionCard } from "./SuggestionCard";

/** A well-known skill, which comes from its repository when it is installed. */
export function SkillCard({
  skill,
  busy,
  onInstall,
}: {
  skill: SuggestedSkill;
  busy: boolean;
  onInstall: () => void;
}) {
  const [asked, setAsked] = useState(false);
  return (
    <SuggestionCard
      name={skill.name}
      description={skill.description}
      source={skill.id}
      publisher={/github\.com\/([^/]+\/[^/#]+)/.exec(skill.id)?.[1]}
      homepage={skill.source}
      action={
        <Button
          size="xs"
          disabled={busy}
          onClick={() => {
            setAsked(true);
            onInstall();
          }}
        >
          {busy && asked ? t("Downloading…") : t("Install")}
        </Button>
      }
    />
  );
}
