import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { PermissionRule } from "@/ipc/api";
import { backend, sent } from "@/test/backend";
import { openSettings } from "@/test/openSettings";

test("one permission mode for every project", async () => {
  openSettings("permissions");
  expect(await screen.findByRole("radio", { name: /Ask unless allowed/ })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  expect(screen.queryByRole("combobox", { name: "Project" })).not.toBeInTheDocument();

  await userEvent.click(screen.getByRole("radio", { name: /Never ask/ }));

  await waitFor(() =>
    expect(sent("updateSettingsCommand")).toEqual([{ patch: { permissionMode: "never_ask" } }]),
  );
});

test("the mode is picked from the keyboard, and not saved again when it is the one there is", async () => {
  openSettings("permissions");
  (await screen.findByRole("radio", { name: /Ask unless allowed/ })).focus();
  await userEvent.keyboard("{Enter}");

  screen.getByRole("radio", { name: /Always ask/ }).focus();
  await userEvent.keyboard(" ");

  await waitFor(() =>
    expect(sent("updateSettingsCommand")).toEqual([{ patch: { permissionMode: "always_ask" } }]),
  );
});

test("an empty allowlist says how to fill it", async () => {
  openSettings("permissions");

  const allowlist = await screen.findByRole("list", { name: "Allowlist" });

  await waitFor(() => expect(allowlist).toHaveTextContent("Nothing yet"));
});

test("a rule is removed from the allowlist", async () => {
  let rules: PermissionRule[] = [{ id: "r1", tool: "bash", pattern: "pnpm test", createdAt: "" }];
  backend.commands.listPermissionRulesCommand = async () => ({ rules });
  backend.commands.deletePermissionRuleCommand = async () => {
    rules = [];
    return null;
  };
  openSettings("permissions");
  const allowlist = await screen.findByRole("list", { name: "Allowlist" });

  await userEvent.click(await within(allowlist).findByRole("button", { name: "Remove rule bash pnpm test" }));

  await waitFor(() => expect(allowlist).toHaveTextContent("Nothing yet"));
  expect(sent("deletePermissionRuleCommand")).toEqual([{ ruleId: "r1" }]);
});
