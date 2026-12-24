import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { Effort, Session } from "@/ipc/api";
import { backend } from "@/test/backend";
import { localModel, opus, session } from "@/test/fakeBackend";
import { renderShell } from "@/test/renderShell";
import { clampEffort, optionsSummary, type OptionValues } from "./ModelOptions";

const DEFAULTS: OptionValues = { effort: null, defaultEffort: "high", compactAt: null };

/** Opens the model menu of a session on Opus, which unfolds its options. */
async function openOptions(fields: Partial<Session> = {}) {
  renderShell({ sessions: [session({ id: "s1", title: "Docs", model: opus.key, ...fields })] }, "s1");
  await userEvent.click(await screen.findByRole("button", { name: /^Model:/ }));
  const menu = await screen.findByRole("menu", { name: "Model" });
  return { menu, panel: within(menu).getByRole("group", { name: "Opus 5.5 options" }) };
}

test("the input has no sessions, permission or options buttons: reasoning and context live in the model menu", async () => {
  renderShell({ sessions: [session({ id: "s1", title: "Docs", model: opus.key })] }, "s1");

  await screen.findByRole("button", { name: /^Model:/ });

  expect(screen.getByRole("button", { name: "No active" }).closest("header")).not.toBeNull();
  expect(screen.queryByRole("button", { name: /^Permissions:/ })).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: /^Model options/ })).not.toBeInTheDocument();
});

test("the current model's options start unfolded, and fold", async () => {
  const { menu } = await openOptions();
  const toggle = within(menu).getByRole("button", { name: "Options for Opus 5.5" });
  expect(toggle).toHaveAttribute("aria-expanded", "true");

  await userEvent.click(toggle);

  await waitFor(() =>
    expect(within(menu).queryByRole("group", { name: "Opus 5.5 options" })).not.toBeInTheDocument(),
  );
});

test("only what the model takes is offered, and never the size of its window", async () => {
  const { menu, panel } = await openOptions();

  const reasoning = within(panel).getByRole("group", { name: "Reasoning" });
  // Opus 5.5 can't turn thinking off.
  expect(within(reasoning).queryByRole("button", { name: "Off" })).not.toBeInTheDocument();
  expect(within(reasoning).getByRole("button", { name: "High" })).toHaveAttribute("aria-pressed", "true");
  expect(within(menu).queryByText(/\b1M\b/)).not.toBeInTheDocument();
});

test("the options are saved on the session while the menu stays open", async () => {
  const { panel } = await openOptions();

  await userEvent.click(within(panel).getByRole("button", { name: "Extra high" }));
  await waitFor(() => expect(backend.sessions[0]!.effort).toBe("xhigh"));
  const context = within(panel).getByRole("group", { name: "Context" });
  await userEvent.click(within(context).getByRole("button", { name: "Compact at 200K" }));

  await waitFor(() => expect(backend.sessions[0]!.compactAt).toBe(200_000));
  const summary = "Model: Opus 5.5, Extra high · 200K ctx";
  expect(await screen.findByRole("button", { name: summary })).toBeInTheDocument();
});

test("the reasoning goes back to the default", async () => {
  const { panel } = await openOptions({ effort: "xhigh" });

  await userEvent.click(within(panel).getByRole("button", { name: /Use default/ }));

  await waitFor(() => expect(backend.sessions[0]!.effort).toBeNull());
});

test.each<[Effort, Effort[], Effort]>([
  ["high", ["low", "high"], "high"],
  ["max", ["low", "medium"], "medium"],
  ["medium", ["low", "high"], "low"],
  ["off", ["low", "high"], "low"],
  ["max", [], "max"],
])("the effort %s becomes, of %j, %s", (wanted, supported, expected) => {
  expect(clampEffort(wanted, supported)).toBe(expected);
});

test.each<[string, Partial<OptionValues>, string]>([
  ["the default effort", {}, "High"],
  ["what was chosen", { effort: "max", compactAt: 200_000 }, "Max · 200K ctx"],
  ["not a threshold it doesn't have", { compactAt: 123 }, "High"],
])("the summary shows %s", (_what, values, expected) => {
  expect(optionsSummary(opus, { ...DEFAULTS, ...values })).toBe(expected);
});

test("the summary says when there is no thinking, and nothing about what a model doesn't take", () => {
  const values: OptionValues = { ...DEFAULTS, effort: "off", compactAt: 200_000 };

  expect(optionsSummary(localModel("qwen3", { efforts: ["off", "low"] }), values)).toBe("No thinking");
  expect(optionsSummary(localModel("qwen3"), values)).toBe("");
  expect(optionsSummary(undefined, values)).toBe("");
});
