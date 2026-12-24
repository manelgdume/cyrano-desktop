import { open } from "@tauri-apps/plugin-dialog";
import { screen, waitFor } from "@testing-library/react";
import { vi } from "vitest";
import { useUi } from "@/stores/ui";
import { backend, sent } from "@/test/backend";
import { answer, openChanges, pick } from "@/test/sourceControl";

const URL = "https://example.com/me/web.git";

test("cloning opens the new folder as a project", async () => {
  vi.mocked(open).mockResolvedValue("/code");
  const panel = await openChanges();

  await pick(panel, "More source control actions", "Clone…");
  await answer("Clone a repository", URL);

  await waitFor(() => expect(useUi.getState().homeProjectId).toBe(backend.projects.at(-1)!.id));
  expect(sent("cloneRepositoryCommand")).toEqual([{ url: URL, parent: "/code" }]);
  expect(backend.projects.at(-1)).toMatchObject({ name: "web", rootPath: "/code/web" });
});

test("nothing is cloned without a folder to put it in", async () => {
  vi.mocked(open).mockResolvedValue(null);
  const panel = await openChanges();

  await pick(panel, "More source control actions", "Clone…");
  await answer("Clone a repository", URL);

  await waitFor(() => expect(open).toHaveBeenCalledOnce());
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent("cloneRepositoryCommand")).toEqual([]);
});
