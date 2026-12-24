import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { backend, sent, startBackend } from "@/test/backend";
import { plugin } from "@/test/fakeBackend";
import { renderWithQuery } from "@/test/render";
import { EditSkillForm } from "./EditSkillForm";

const spec = {
  kind: "skill" as const,
  content: "Run it.",
  applies: "when_relevant" as const,
  files: ["run.py"],
};

test("a skill is read and changed, and its files stay in sight", async () => {
  startBackend({});
  backend.commands.updateSkillCommand = async () => null;
  const onDone = vi.fn();
  const skill = plugin({ id: "p", name: "PDF", description: "For PDFs", spec });
  renderWithQuery(<EditSkillForm skill={skill} spec={spec} onDone={onDone} />);
  expect(screen.getByLabelText("When to use it")).toBeRequired();
  expect(screen.getByText("Its files: run.py")).toBeInTheDocument();

  await userEvent.type(screen.getByLabelText("Instructions"), " Then stop.");
  await userEvent.selectOptions(screen.getByLabelText("The agent reads it"), "Always: in every prompt");
  await userEvent.click(screen.getByRole("button", { name: "Save" }));

  await waitFor(() => expect(onDone).toHaveBeenCalled());
  const content = "Run it. Then stop.";
  expect(sent("updateSkillCommand")).toEqual([
    { pluginId: "p", name: "PDF", description: "For PDFs", content, applies: "always" },
  ]);
});
