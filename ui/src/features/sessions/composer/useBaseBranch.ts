import { useState } from "react";
import { useBranches } from "@/app/queries/git";
import { useUpdateSession } from "@/app/queries/sessions";
import { useSettings } from "@/app/queries/settings";
import type { Project, Session } from "@/ipc/api";
import { changeTo } from "@/ipc/change";
import { isEmptySession } from "../status";

/** The branch the session's worktree starts from; `null` is the checked-out one. */
export function useBaseBranch(session?: Session, project?: Project) {
  const settings = useSettings().data;
  const update = useUpdateSession();
  // The landing's choice, for the session it creates, in the project it was made for.
  const [picked, setPicked] = useState<{ projectId: string; name: string | null } | null>(null);

  // Picked until the session's worktree exists, and only when it will have one.
  const unstarted = !session || (isEmptySession(session) && !session.worktreePath);
  const canPick = unstarted && !!project && !!settings?.worktreePerAgent;
  const branches = useBranches(project?.id ?? null, canPick).data ?? [];
  const pickedHere = picked && picked.projectId === project?.id ? picked.name : null;

  return {
    /** What there is to choose from; empty when it can't be chosen. */
    choices: canPick ? branches : [],
    value: session ? session.baseBranch : pickedHere,
    /** For the session the landing creates. */
    forNewSession: canPick ? pickedHere : null,
    /** Forgets the landing's choice, once a session was created with it. */
    reset: () => setPicked(null),
    pick: (name: string | null) => {
      if (session) update.mutate({ id: session.id, baseBranch: changeTo(name) });
      else if (project) setPicked({ projectId: project.id, name });
    },
  };
}

export type BaseBranch = ReturnType<typeof useBaseBranch>;
