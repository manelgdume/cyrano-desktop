import { waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { sent } from "@/test/backend";
import { openChanges, pick } from "@/test/sourceControl";

test("the project folder switches to a branch", async () => {
  const panel = await openChanges();

  await pick(panel, "Branch: main", "develop");

  expect(await within(panel).findByRole("button", { name: "Branch: develop" })).toBeInTheDocument();
  expect(sent("switchBranchCommand")).toEqual([{ projectId: "p1", branch: "develop", create: false }]);
});

test("the project folder switches to a new branch by typing its name", async () => {
  const panel = await openChanges();

  await userEvent.click(within(panel).getByRole("button", { name: "Branch: main" }));
  await userEvent.type(await within(panel).findByLabelText("Search or create a branch"), "fix/login{Enter}");

  await waitFor(() =>
    expect(sent("switchBranchCommand")).toEqual([{ projectId: "p1", branch: "fix/login", create: true }]),
  );
});
