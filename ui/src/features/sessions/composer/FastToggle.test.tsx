import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { backend } from "@/test/backend";
import { localModel, opus, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";

const find = () => screen.findByRole("button", { name: "Fast mode" });

test("the fast mode is turned on and off beside the message, and says what it costs", async () => {
  renderShell({ sessions: [session({ id: "s1", model: opus.key })] }, "s1");
  const toggle = await find();
  expect(toggle).toHaveAttribute("aria-pressed", "false");
  await waitFor(() => expect(toggle).toHaveAttribute("title", expect.stringContaining("at twice the price")));

  await userEvent.click(toggle);
  await waitFor(() => expect(toggle).toHaveAttribute("aria-pressed", "true"));
  expect(backend.sessions[0]!.fast).toBe(true);
  expect(toggle).toHaveTextContent("Fast· 2× price");
  await userEvent.click(toggle);

  await waitFor(() => expect(backend.sessions[0]!.fast).toBe(false));
});

test("a model without a fast mode has no toggle, even when the session was fast", async () => {
  const slow = localModel("qwen3");
  renderShell({ models: [opus, slow], sessions: [session({ id: "s1", model: slow.key, fast: true })] }, "s1");

  await screen.findByRole("button", { name: "Model: qwen3" });

  expect(screen.queryByRole("button", { name: "Fast mode" })).not.toBeInTheDocument();
});
