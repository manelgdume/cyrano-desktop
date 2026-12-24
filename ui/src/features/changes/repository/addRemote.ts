import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands } from "@/ipc/api";
import { promptText } from "@/stores/ask";
import { remoteChoices } from "./pickers";
import type { GitCommand } from "./useGitCommand";

/** Asks for the address and the name of a remote, and adds it; `null` when dismissed. */
export async function addRemote(
  scope: Scope,
  git: GitCommand,
): Promise<{ name: string; fetchError: string | null } | null> {
  const url = await promptText({
    title: t("Add a remote"),
    body: t("The address of the repository."),
    placeholder: "https://github.com/owner/repository.git",
    action: t("Next"),
  });
  if (!url) return null;
  const isFirst = (await remoteChoices(scope)).length === 0;
  const name = await promptText({
    title: t("Name of the remote"),
    value: isFirst ? "origin" : "",
    placeholder: "upstream",
    action: t("Add remote"),
  });
  if (!name) return null;
  const { fetchError } = await git(
    commands.changeRemoteCommand({ ...scope, action: { type: "add", name, url } }),
  );
  return { name, fetchError };
}
