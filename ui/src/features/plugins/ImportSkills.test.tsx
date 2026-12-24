import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { open } from "@tauri-apps/plugin-dialog";
import { vi } from "vitest";
import type { FoundSkill, Plugin } from "@/ipc/api";
import { backend, sent, startBackend } from "@/test/backend";
import { plugin } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { ImportSkills } from "./ImportSkills";

const found = (path: string): FoundSkill => ({
  id: `https://github.com/acme/skills#${path}`,
  path,
  name: path,
  description: `For ${path}`,
  files: [],
});

/** The form, when what is looked in has those skills. */
function showImport(skills: FoundSkill[], plugins: Plugin[] = []) {
  startBackend({});
  backend.commands.findSkillsCommand = async () => ({ skills });
  backend.commands.installSkillsCommand = async () => null;
  const onDone = vi.fn();
  renderWithQuery(<ImportSkills plugins={plugins} onDone={onDone} />);
  return onDone;
}

const press = (name: string) => userEvent.click(screen.getByRole("button", { name }));

test("the skills of a repository are looked for, and the chosen ones installed", async () => {
  const onDone = showImport([found("pdf"), found("word"), found("excel")]);
  expect(screen.getByRole("button", { name: "Install" })).toBeDisabled();

  await userEvent.type(screen.getByLabelText("Where they are"), " acme/skills {Enter}");
  await userEvent.click(await screen.findByRole("checkbox", { name: "pdf" }));
  await userEvent.click(screen.getByRole("checkbox", { name: "excel" }));
  await press("Install 2 skills");

  await waitFor(() => expect(onDone).toHaveBeenCalled());
  expect(sent("findSkillsCommand")).toEqual([{ source: "acme/skills" }]);
  expect(sent("installSkillsCommand")).toEqual([{ source: "acme/skills", paths: ["pdf", "excel"] }]);
});

test("what is installed is what was found, whatever is typed later", async () => {
  showImport([found("pdf")]);
  await userEvent.type(screen.getByLabelText("Where they are"), "acme/skills{Enter}");
  await screen.findByRole("checkbox", { name: "pdf", checked: true });

  await userEvent.type(screen.getByLabelText("Where they are"), "-other");
  await press("Install 1 skill");

  await waitFor(() =>
    expect(sent("installSkillsCommand")).toEqual([{ source: "acme/skills", paths: ["pdf"] }]),
  );
});

test("a folder is looked in as soon as it is chosen", async () => {
  vi.mocked(open).mockResolvedValueOnce("C:/skills");
  showImport([found("pdf"), found("word")]);

  await press("Choose folder…");
  await screen.findByText("2 skills found");
  await press("Choose all");

  expect(sent("findSkillsCommand")).toEqual([{ source: "C:/skills" }]);
  expect(screen.getByRole("button", { name: "Install 2 skills" })).toBeEnabled();
});

test("one that is here already says that it will be updated", async () => {
  const installed = plugin({ id: "p", name: "pdf", source: found("pdf").id });
  showImport([found("pdf"), found("word")], [installed]);

  await userEvent.type(screen.getByLabelText("Where they are"), "acme/skills{Enter}");

  expect(await screen.findAllByText("Installed: it will be updated.")).toHaveLength(1);
});

test("a repository that can't be read says why", async () => {
  const onDone = showImport([]);
  backend.commands.findSkillsCommand = async () => {
    throw { kind: "unavailable", message: "could not download" };
  };

  await userEvent.type(screen.getByLabelText("Where they are"), "acme/nothing{Enter}");

  expect(await screen.findByText("could not download")).toBeInTheDocument();
  expect(onDone).not.toHaveBeenCalled();
});
