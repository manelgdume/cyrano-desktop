import type { Project } from "@/ipc/api";
import { AnimatePresence, motion, rise, slow } from "@/lib/motion";
import { BranchMenu } from "./BranchMenu";
import type { BaseBranch } from "./composer/useBaseBranch";
import { ProjectMenu } from "./ProjectMenu";

/** Where a new session starts, under its input: the project, until the session exists, and the
 *  branch. */
export function StartingPoint({
  open,
  project,
  baseBranch,
}: {
  open: boolean;
  /** Only while it can change. */
  project?: Project;
  baseBranch: BaseBranch;
}) {
  return (
    <AnimatePresence>
      {open && (
        <motion.div key="starting-point" {...rise} transition={slow} className="flex items-center gap-0.5">
          {project && <ProjectMenu project={project} />}
          {baseBranch.choices.length > 0 && (
            <BranchMenu branches={baseBranch.choices} value={baseBranch.value} onPick={baseBranch.pick} />
          )}
        </motion.div>
      )}
    </AnimatePresence>
  );
}
