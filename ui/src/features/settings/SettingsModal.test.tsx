import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend } from "@/test/backend";
import { openSettings } from "@/test/openSettings";
import { renderShell } from "@/test/renderShell";

test("settings open as a modal over what is on screen, and close with Escape", async () => {
  renderShell();
  await userEvent.click(await screen.findByLabelText("Message for the agent"));

  await userEvent.keyboard("{Control>},{/Control}");
  const dialog = await screen.findByRole("dialog", { name: "Settings" });
  expect(within(dialog).getByRole("navigation", { name: "Settings sections" })).toBeInTheDocument();
  expect(screen.getByLabelText("Message for the agent")).toBeInTheDocument();
  await userEvent.keyboard("{Escape}");

  await waitFor(() => expect(dialog).not.toBeInTheDocument());
});

test("the section open is marked in the list", async () => {
  openSettings("models");
  expect(screen.getByRole("button", { name: "Models" })).toHaveAttribute("aria-current", "page");

  await userEvent.click(screen.getByRole("button", { name: "About" }));

  expect(screen.getByRole("button", { name: "About" })).toHaveAttribute("aria-current", "page");
  expect(await screen.findByText("Version 0.1.0")).toBeInTheDocument();
});

test("settings that can't be loaded say why", async () => {
  backend.commands.getSettingsCommand = async () => {
    throw { kind: "internal", message: "The database is locked" };
  };

  openSettings("profile");

  expect(await screen.findByText("Could not load settings: The database is locked")).toBeInTheDocument();
});
