import { useReducedMotion } from "motion/react";
import type { Scope } from "@/app/queries/keys";
import { useProject, useProjects } from "@/app/queries/projects";
import { PageCard } from "@/components/page";
import { AnimatePresence, dock, Drawer, motion, rise, slow, Swap } from "@/lib/motion";
import { useUi, type OpenFile } from "@/stores/ui";
import { Feed } from "@/features/agent/Feed";
import { TaskList } from "@/features/agent/TaskList";
import { BranchFileViewer } from "@/features/changes/BranchFileViewer";
import { FileViewer } from "@/features/changes/FileViewer";
import { RightPanel } from "@/features/shell/RightPanel";
import { Composer } from "./composer/Composer";
import { Landing } from "./Landing";
import { SessionHeader } from "./SessionHeader";
import { useActiveAgent } from "./useActiveAgent";
import { useLanding } from "./useLanding";

/** Main page: session header, feed or file, composer, and the tabbed side panel. */
export function SessionView() {
  const projects = useProjects();
  const homeProjectId = useUi((ui) => ui.homeProjectId);
  const file = useUi((ui) => ui.file);
  const rightOpen = useUi((ui) => ui.rightOpen);

  // Terminals live in the side panel; the center always shows an agent (or the landing).
  const session = useActiveAgent();
  const chosen = useProject(session?.projectId ?? homeProjectId);
  const project = chosen ?? (session ? undefined : projects.data?.[0]);
  const scope = project ? { projectId: project.id, sessionId: session?.id ?? null } : null;
  const { landing, launched } = useLanding(session);

  return (
    <>
      <PageCard as="section">
        <SessionHeader project={project} session={session} />
        <div className="relative flex min-h-0 flex-1 flex-col">
          {/* Taken out of the flow as it leaves, so it fades where it was while the input moves. */}
          <AnimatePresence mode="popLayout">
            {landing && (
              <motion.div
                key="landing"
                {...rise}
                transition={slow}
                className="flex min-h-0 flex-1 flex-col justify-end"
              >
                {/* Padding of its own would add to its half, and the input would jump as it leaves. */}
                <div className="flex flex-col items-center px-6 pb-7">
                  {projects.isSuccess && <Landing hasProject={!!project} />}
                </div>
              </motion.div>
            )}
          </AnimatePresence>
          {!landing && (
            <Swap
              id={file ? `file:${file.branch ?? ""}:${file.path}` : (session?.id ?? "loading")}
              className="flex min-h-0 flex-1 flex-col"
            >
              {file && scope && <OpenedFile file={file} scope={scope} branch={session?.branch} />}
              {!file && session && <Feed session={session} launched={launched} />}
            </Swap>
          )}
          {!landing && session && <TaskList key={session.id} session={session} />}
          <Composer session={session} project={project} landing={landing} />
          <Dock raised={landing} />
        </div>
      </PageCard>
      <Drawer open={rightOpen}>
        <RightPanel scope={scope} gitSession={session} />
      </Drawer>
    </>
  );
}

/** The file in the center: from the folder on screen, whose branch is `branch`, or from another. */
function OpenedFile({ file, scope, branch }: { file: OpenFile; scope: Scope; branch?: string | null }) {
  if (file.branch) return <BranchFileViewer scope={scope} path={file.path} branch={file.branch} />;
  return <FileViewer scope={scope} path={file.path} mode={file.mode} branch={branch} />;
}

/** The space under the input: as much as over it on the landing, which leaves the input in the
 *  middle, and none in a conversation. The input slides as it opens and closes. */
function Dock({ raised }: { raised: boolean }) {
  const still = useReducedMotion();
  return (
    <motion.div
      aria-hidden="true"
      initial={false}
      animate={{ flexGrow: raised ? 1 : 0 }}
      transition={still ? { duration: 0 } : dock}
      className="basis-0"
    />
  );
}
