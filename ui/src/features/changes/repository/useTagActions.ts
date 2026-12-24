import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { commands } from "@/ipc/api";
import { promptText } from "@/stores/ask";
import { confirm } from "@/stores/confirm";
import { pickRemote, pickTag, remoteChoices } from "./pickers";
import { useGitCommand, type Run } from "./useGitCommand";

type TagAction = Parameters<typeof commands.changeTagCommand>[0]["action"];

/** Creating, deleting and pushing tags. */
export function useTagActions(scope: Scope, run: Run) {
  const git = useGitCommand(scope.projectId);
  const changeTag = (action: TagAction) => git(commands.changeTagCommand({ ...scope, action }));

  /** The only remote there is, or the one picked. */
  const remoteToDeleteFrom = async () => {
    const remotes = await remoteChoices(scope);
    return remotes.length === 1 ? remotes[0]!.value : pickRemote(scope, t("Delete the tag from"));
  };

  return {
    create: () =>
      run(async () => {
        const name = await promptText({
          title: t("Create tag"),
          body: t("It marks the current commit."),
          placeholder: "v1.0.0",
          action: t("Next"),
        });
        if (!name) return;
        const message = await promptText({
          title: t("Message of the tag"),
          body: t("Leave it blank for a tag with only a name."),
          action: t("Create tag"),
          optional: true,
        });
        if (message === null) return;
        await changeTag({ type: "create", name, message: message || null });
        return t("Tag {tag} created.", { tag: name });
      }),
    delete: () =>
      run(async () => {
        const name = await pickTag(scope, t("Delete tag"));
        if (!name) return;
        await changeTag({ type: "delete", name });
        return t("Tag {tag} deleted.", { tag: name });
      }),
    deleteRemote: () =>
      run(async () => {
        const remote = await remoteToDeleteFrom();
        const name = remote && (await pickTag(scope, t("Delete remote tag"), remote));
        if (!name || !(await confirmRemote(name, remote))) return;
        await changeTag({ type: "delete_remote", remote, name });
        return t("Tag {tag} deleted.", { tag: name });
      }),
    push: () =>
      run(async () => {
        await changeTag({ type: "push" });
        return t("Tags pushed.");
      }),
  };
}

const confirmRemote = (tag: string, remote: string) =>
  confirm({
    title: t("Delete {tag} from {remote}?", { tag, remote }),
    body: t("It is deleted for everyone who uses that repository. Your local tag stays."),
    action: t("Delete tag"),
  });
