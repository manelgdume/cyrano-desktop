import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { SessionUsage, Usage } from "@/ipc/api";
import { useUi } from "@/stores/ui";
import { backend, sent, startBackend } from "@/test/backend";
import { localModel, session as listed } from "@/test/fakeBackend";
import { openSettings } from "@/test/openSettings";
import { usageTotal } from "@/test/usage";

const used = (id: string, title: string): SessionUsage => ({
  session: { id, title, project: "shop" },
  total: usageTotal({ dollars: 1.5 }),
});

const usage: Usage = {
  total: usageTotal({ dollars: 4.5, promptTokens: 2_000_000, cachedTokens: 500_000, outputTokens: 30_000 }),
  providers: [
    {
      id: "openai",
      label: "OpenAI",
      total: usageTotal({ dollars: 4.5 }),
      models: [{ modelId: "gpt-5.5", total: usageTotal({ dollars: 4.5, outputTokens: 2_000 }) }],
    },
    {
      id: "ollama",
      label: "Ollama",
      total: usageTotal({ freeCalls: 10 }),
      models: [{ modelId: "gemma4", total: usageTotal({ freeCalls: 10 }) }],
    },
  ],
  sessions: [{ session: null, total: usageTotal({ dollars: 3 }) }, used("s1", "Fix the login")],
};

const spend = (spent: Usage) => (backend.commands.getUsageCommand = async () => spent);

test("what was spent is shown in total, by provider and by session", async () => {
  spend({ ...usage, total: { ...usage.total, unmeasuredCalls: 2 } });

  openSettings("usage");

  const total = await screen.findByRole("group", { name: "Total" });
  expect(total).toHaveTextContent("$4.50");
  expect(total).toHaveTextContent("10 calls · 2M tokens read, 500K from the cache · 30K written");
  expect(total).toHaveTextContent("Not in the total: 2 not measured");
  const [openai, ollama] = within(screen.getByRole("list", { name: "By provider" })).getAllByRole("listitem");
  expect(openai).toHaveTextContent("OpenAI$4.50gpt-5.52K tokens$4.50");
  expect(ollama).toHaveTextContent("OllamaFreegemma40 tokensFree");
  const [deleted, session] = within(screen.getByRole("list", { name: "By session" })).getAllByRole(
    "listitem",
  );
  expect(deleted).toHaveTextContent("Deleted sessions$3.00");
  expect(session).toHaveTextContent("Fix the loginshop$1.50");
});

test("models go by their name, or by their id when they are no longer offered", async () => {
  backend.models.push(localModel("gemma4", { label: "Gemma 4" }));
  spend(usage);

  openSettings("usage");

  const providers = await screen.findByRole("list", { name: "By provider" });
  await waitFor(() => expect(providers).toHaveTextContent("Gemma 4"));
  expect(providers).not.toHaveTextContent("gemma4");
  expect(providers).toHaveTextContent("gpt-5.5");
});

test("another period is asked for", async () => {
  openSettings("usage");
  expect(await screen.findByText("No agent has used a model in this period.")).toBeInTheDocument();

  await userEvent.click(screen.getByRole("button", { name: "Everything" }));

  await waitFor(() => expect(sent("getUsageCommand")).toEqual([{ period: "month" }, { period: "all" }]));
});

test("a session is opened from its cost, unless it is archived", async () => {
  startBackend({ sessions: [listed({ id: "s1" })] });
  spend({ ...usage, sessions: [used("s1", "Fix the login"), used("archived", "Old task")] });
  openSettings("usage");
  const open = await screen.findByRole("button", { name: "Fix the login" });
  expect(screen.getByText("Old task")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Old task" })).not.toBeInTheDocument();

  await userEvent.click(open);

  expect(useUi.getState()).toMatchObject({ activeId: "s1", modal: null });
});

test("many sessions show the most expensive ones until asked for all", async () => {
  const sessions = Array.from({ length: 12 }, (_, index) => used(`s${index}`, `Task ${index}`));
  spend({ ...usage, sessions });
  openSettings("usage");
  const list = await screen.findByRole("list", { name: "By session" });
  expect(within(list).getAllByRole("listitem")).toHaveLength(10);

  await userEvent.click(screen.getByRole("button", { name: "Show all 12" }));

  expect(within(list).getAllByRole("listitem")).toHaveLength(12);
});

test("usage that can't be read says why", async () => {
  backend.commands.getUsageCommand = async () => {
    throw { kind: "port", message: "The database is locked" };
  };

  openSettings("usage");

  expect(await screen.findByText(/The database is locked/)).toBeInTheDocument();
});
