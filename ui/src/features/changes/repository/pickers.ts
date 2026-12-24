// What there is to pick from in a repository, and the questions that ask which one. Each answers
// `undefined` when it is dismissed.
import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands, type Branch } from "@/ipc/api";
import { pickOne, promptText, type Choice } from "@/stores/ask";

function branchHint(branch: Branch): string | undefined {
  if (branch.remote) return t("remote");
  return branch.current ? t("current") : undefined;
}

export async function branchChoices(scope: Scope, keep: (branch: Branch) => boolean): Promise<Choice[]> {
  const { branches } = await commands.listBranchesCommand({ projectId: scope.projectId });
  return branches
    .filter(keep)
    .map((branch) => ({ value: branch.name, label: branch.name, hint: branchHint(branch) }));
}

/** The tags here, or on a `remote`. */
export async function tagChoices(scope: Scope, remote: string | null = null): Promise<Choice[]> {
  const { tags } = await commands.listTagsCommand({ ...scope, remote });
  return tags.map((tag) => ({ value: tag.name, label: tag.name, hint: tag.summary }));
}

export async function remoteChoices(scope: Scope): Promise<Choice[]> {
  const { remotes } = await commands.listRemotesCommand(scope);
  return remotes.map((remote) => ({ value: remote.name, label: remote.name, hint: remote.url }));
}

export async function pickBranch(scope: Scope, title: string, keep: (branch: Branch) => boolean) {
  const picked = await pickOne({
    title,
    placeholder: t("Search branches"),
    empty: t("There are no other branches."),
    choices: branchChoices(scope, keep),
  });
  return picked?.value;
}

export async function pickTag(scope: Scope, title: string, remote?: string) {
  const picked = await pickOne({
    title,
    placeholder: t("Search tags"),
    empty: t("There are no tags."),
    choices: tagChoices(scope, remote),
  });
  return picked?.value;
}

export async function pickRemote(scope: Scope, title: string) {
  const picked = await pickOne({
    title,
    placeholder: t("Search remotes"),
    empty: t("This repository has no remotes. Add one first."),
    choices: remoteChoices(scope),
  });
  return picked?.value;
}

export const askBranchName = (title: string, value = "") =>
  promptText({ title, value, placeholder: "feature/name", action: title });
