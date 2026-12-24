import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { sent } from "@/test/backend";
import { openChanges, press, projectFolder } from "@/test/sourceControl";

test("a merge that stopped can be continued", async () => {
  const panel = await openChanges({ operation: "merge" });
  await within(panel).findByText(/^Merge in progress/);

  await userEvent.click(within(panel).getByRole("button", { name: "Continue" }));

  await within(panel).findByText("Finished.");
  await waitFor(() => expect(within(panel).queryByText(/^Merge in progress/)).not.toBeInTheDocument());
  expect(sent("resolveOperationCommand")).toEqual([{ ...projectFolder, action: "continue" }]);
});

test("aborting asks first", async () => {
  const panel = await openChanges({ operation: "rebase" });

  await userEvent.click(await within(panel).findByRole("button", { name: "Abort" }));
  await press("Abort it?", "Cancel");
  await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
  expect(sent("resolveOperationCommand")).toEqual([]);

  await userEvent.click(within(panel).getByRole("button", { name: "Abort" }));
  await press("Abort it?", "Abort");
  await within(panel).findByText("Aborted.");
  expect(sent("resolveOperationCommand")).toEqual([{ ...projectFolder, action: "abort" }]);
});
