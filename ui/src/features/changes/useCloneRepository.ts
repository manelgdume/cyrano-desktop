import { open } from "@tauri-apps/plugin-dialog";
import { t } from "@/app/i18n";
import { commands } from "@/ipc/api";
import { promptText } from "@/stores/ask";
import { useOpenProject } from "@/features/projects/useOpenProject";

/** "Clone…": asks for the address and a folder, clones it there and opens it as a project. */
export function useCloneRepository() {
  const project = useOpenProject();
  return async (onStart: (url: string) => void) => {
    const url = await promptText({
      title: t("Clone a repository"),
      body: t(
        "Its address, over HTTPS or SSH. A private one uses the credentials git already has on this computer.",
      ),
      placeholder: "https://github.com/owner/repository.git",
      action: t("Choose folder…"),
    });
    if (!url) return;
    const parent = await open({ directory: true, multiple: false, title: t("Folder to clone into") });
    if (typeof parent !== "string") return;
    onStart(url);
    const { path } = await commands.cloneRepositoryCommand({ url, parent });
    await project.open(path);
  };
}
