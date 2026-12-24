import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

test("the top bar shows how many agents are working and opens the sessions list", async () => {
  const sessions = [
    session({ id: "s1", title: "Busy", status: "running" }),
    session({ id: "s2", title: "Idle" }),
  ];
  renderShell({ sessions }, "s2");
  const title = await screen.findByRole("heading", { level: 1, name: "Idle" });
  const header = title.closest("header")!;

  await userEvent.click(within(header).getByRole("button", { name: "1 active" }));

  expect(await screen.findByRole("dialog", { name: "Sessions" })).toBeInTheDocument();
  expect(within(header).queryByRole("button", { name: "More options" })).not.toBeInTheDocument();
});
