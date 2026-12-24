import { useQueryClient } from "@tanstack/react-query";
import { refreshGit } from "@/app/queries/git";

/** Waits for a git command, then refreshes everything git: one that fails may have changed
 *  things too. */
export type GitCommand = <T>(command: Promise<T>) => Promise<T>;

export function useGitCommand(projectId: string): GitCommand {
  const queryClient = useQueryClient();
  return async (command) => {
    try {
      return await command;
    } finally {
      refreshGit(queryClient, projectId);
    }
  };
}

/** Does something, and says what it returns: see `useActionReport`. */
export type Run = (action: () => Promise<string | void>) => Promise<void>;
