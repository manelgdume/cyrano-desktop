import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { sent } from "@/test/backend";
import { session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

test("a running agent is stopped from the input", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Busy", status: "running" })] }, "s1");

  await userEvent.click(await screen.findByRole("button", { name: "Stop agent" }));

  await waitFor(() => expect(sent("stopSessionCommand")).toEqual([{ sessionId: "s1" }]));
});
