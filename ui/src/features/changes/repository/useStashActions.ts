import { t } from "@/app/i18n";
import type { Scope } from "@/app/queries/keys";
import { relativeTime } from "@/features/agent/format";
import { commands, type Stash, type StashAction, type StashScope } from "@/ipc/api";
import { pickOne, promptText, showPatch } from "@/stores/ask";
import { confirm } from "@/stores/confirm";
import { useGitCommand, type Run } from "./useGitCommand";

/** Putting changes aside, looking at them and bringing them back. */
export function useStashActions(scope: Scope, run: Run) {
  const git = useGitCommand(scope.projectId);
  const changeStash = (action: StashAction) => git(commands.changeStashCommand({ ...scope, action }));

  const apply = async (stash: Stash | undefined) => {
    if (!stash) return;
    await changeStash({ type: "apply", id: stash.id });
    return t("Stash applied. It is still saved.");
  };
  const pop = async (stash: Stash | undefined) => {
    if (!stash) return;
    await changeStash({ type: "pop", id: stash.id });
    return t("Stash restored.");
  };

  return {
    save: (stashScope: StashScope, suggested: string) =>
      run(async () => {
        const message = await promptText({
          title: t("Stash changes"),
          body: t("A name to find them by. It can be blank."),
          value: suggested,
          action: t("Stash"),
          optional: true,
        });
        if (message === null) return;
        await changeStash({ type: "save", message: message || null, scope: stashScope });
        return t("Changes stashed.");
      }),
    applyLatest: () => run(async () => apply(await latestStash(scope))),
    apply: () => run(async () => apply(await pickStash(scope, t("Apply stash")))),
    popLatest: () => run(async () => pop(await latestStash(scope))),
    pop: () => run(async () => pop(await pickStash(scope, t("Pop stash")))),
    drop: () =>
      run(async () => {
        const stash = await pickStash(scope, t("Drop stash"));
        if (!stash || !(await confirmDrop(stash))) return;
        await changeStash({ type: "drop", id: stash.id });
        return t("Stash deleted.");
      }),
    clear: () =>
      run(async () => {
        if (!(await confirmClear())) return;
        await changeStash({ type: "clear" });
        return t("Stashes deleted.");
      }),
    view: () =>
      run(async () => {
        const stash = await pickStash(scope, t("View stash"));
        if (!stash) return;
        const files = commands.getStashCommand({ ...scope, id: stash.id }).then((response) => response.files);
        showPatch(stash.message, files);
      }),
  };
}

const latestStash = async (scope: Scope) => (await commands.listStashesCommand(scope)).stashes[0];

async function pickStash(scope: Scope, title: string): Promise<Stash | undefined> {
  const { stashes } = await commands.listStashesCommand(scope);
  const picked = await pickOne({
    title,
    placeholder: t("Search stashes"),
    empty: t("There are no stashes."),
    choices: stashes.map((stash) => ({
      value: stash.id,
      label: stash.message,
      hint: relativeTime(stash.time),
    })),
  });
  return stashes.find((stash) => stash.id === picked?.value);
}

const confirmDrop = (stash: Stash) =>
  confirm({
    title: t("Delete this stash?"),
    body: t("“{name}” and its changes are lost. This can't be undone.", { name: stash.message }),
    action: t("Delete stash"),
  });

const confirmClear = () =>
  confirm({
    title: t("Delete every stash?"),
    body: t("All of them and their changes are lost. This can't be undone."),
    action: t("Delete all"),
  });
