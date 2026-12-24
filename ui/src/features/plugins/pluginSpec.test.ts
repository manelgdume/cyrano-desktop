import type { CatalogEntry } from "@/ipc/api";
import { catalogEntry } from "@/test/fakeBackend";
import {
  EMPTY_DRAFT,
  fromCatalog,
  fromDraft,
  splitArgs,
  type PluginDraft,
  type PluginKind,
} from "./pluginSpec";

const spec = (kind: PluginKind, draft: Partial<PluginDraft>) =>
  fromDraft(kind, { ...EMPTY_DRAFT, ...draft }).spec;

test("a command line is split into words, quoted parts whole", () => {
  expect(splitArgs(`npx -y "my server" 'two words'  .`)).toEqual([
    "npx",
    "-y",
    "my server",
    "two words",
    ".",
  ]);
  expect(splitArgs("  ")).toEqual([]);
});

test("a server is run by its command", () => {
  expect(spec("mcp", { content: "npx -y server" })).toEqual({
    kind: "mcp",
    transport: { type: "stdio", command: "npx", args: ["-y", "server"], env: [], secrets: [] },
  });
});

test("a server is reached by its address", () => {
  expect(spec("mcp", { content: " https://example.com/mcp " })).toEqual({
    kind: "mcp",
    transport: { type: "http", url: "https://example.com/mcp", headers: [], secrets: [] },
  });
});

test("a skill keeps its text as written, and is read when it is needed unless said otherwise", () => {
  const skill = { kind: "skill", content: " Always…\n", files: [] };

  expect(spec("skill", { content: " Always…\n" })).toEqual({ ...skill, applies: "when_relevant" });
  expect(spec("skill", { content: " Always…\n", applies: "always" })).toEqual({
    ...skill,
    applies: "always",
  });
});

const settings = [
  { id: 1, name: " API_KEY ", value: " k123 ", secret: true },
  { id: 2, name: "REGION", value: "eu", secret: false },
  { id: 3, name: "", value: "", secret: true },
];

test("the secrets of a server of your own go apart, and what is blank nowhere", () => {
  const secrets = [{ name: "API_KEY", value: "k123" }];
  const plain = [["REGION", "eu"]];

  const command = fromDraft("mcp", { ...EMPTY_DRAFT, content: "npx server", settings });
  const url = fromDraft("mcp", { ...EMPTY_DRAFT, content: "https://acme.com/mcp", settings });

  expect(command.secrets).toEqual(secrets);
  expect(command.spec).toMatchObject({ transport: { type: "stdio", env: plain, secrets: ["API_KEY"] } });
  expect(url.secrets).toEqual(secrets);
  expect(url.spec).toMatchObject({ transport: { type: "http", headers: plain, secrets: ["API_KEY"] } });
});

test("a hook is for its tools, and for what their command or file has", () => {
  const draft = { event: "tool_failed", tools: ["bash"], content: "make lint" } as const;

  expect(spec("hook", { ...draft, tools: ["bash"], pattern: " git push " })).toEqual({
    kind: "hook",
    event: "tool_failed",
    tools: ["bash"],
    pattern: "git push",
    command: "make lint",
  });
  expect(spec("hook", { ...draft, tools: ["bash"], pattern: " " })).toMatchObject({ pattern: null });
  // Neither has a command or a file: with it, the hook would never run.
  const tools = ["spawn_agent", "mcp__*"];
  expect(spec("hook", { ...draft, tools, pattern: "git push" })).toMatchObject({ pattern: null });
});

test("a hook that is not about a tool forgets the tools chosen before for another moment", () => {
  expect(spec("hook", { event: "run_ended", tools: ["bash"], pattern: "x", content: "beep" })).toEqual({
    kind: "hook",
    event: "run_ended",
    tools: [],
    pattern: null,
    command: "beep",
  });
});

type Transport = Extract<CatalogEntry["spec"], { kind: "mcp" }>["transport"];
type Input = CatalogEntry["inputs"][number];
const server = (transport: Transport, inputs: Input[]) =>
  catalogEntry({ id: "acme/weather", name: "weather", spec: { kind: "mcp", transport }, inputs });
const input = (name: string, fields: Partial<Input> = {}): Input => ({
  name,
  description: "",
  required: false,
  secret: false,
  default: null,
  prefix: null,
  ...fields,
});

test("plain values go to the environment, and secrets apart for the keychain", () => {
  const command = { type: "stdio" as const, command: "npx", args: ["-y", "@acme/weather"] };
  const weather = server({ ...command, env: [["REGION", "eu"]], secrets: ["WEATHER_KEY"] }, [
    input("WEATHER_KEY", { required: true, secret: true }),
    input("UNITS", { default: "metric" }),
    input("DEBUG_TOKEN", { secret: true }),
  ]);

  expect(fromCatalog(weather, { WEATHER_KEY: " k123 " })).toEqual({
    secrets: [{ name: "WEATHER_KEY", value: "k123" }],
    spec: {
      kind: "mcp",
      transport: {
        ...command,
        env: [
          ["REGION", "eu"],
          ["UNITS", "metric"],
        ],
        secrets: ["WEATHER_KEY"],
      },
    },
  });
});

test("the values of a remote server are headers, and a secret one goes apart too", () => {
  const url = "https://example.com/mcp";
  const weather = server({ type: "http", url, headers: [], secrets: ["Authorization"] }, [
    input("Authorization", { description: "Format: Bearer {token}", required: true, secret: true }),
    input("X-Region"),
  ]);

  expect(fromCatalog(weather, { Authorization: "Bearer t", "X-Region": "eu" })).toEqual({
    secrets: [{ name: "Authorization", value: "Bearer t" }],
    spec: {
      kind: "mcp",
      transport: { type: "http", url, headers: [["X-Region", "eu"]], secrets: ["Authorization"] },
    },
  });
});

test.each([
  ["is put before the key", " t ", "Bearer t"],
  ["is not put twice", "bearer t", "bearer t"],
])("what a header starts with %s", (_what, typed, value) => {
  const transport = {
    type: "http" as const,
    url: "https://example.com",
    headers: [],
    secrets: ["Authorization"],
  };
  const key = input("Authorization", { required: true, secret: true, prefix: "Bearer " });

  const { secrets } = fromCatalog(server(transport, [key]), { Authorization: typed });

  expect(secrets).toEqual([{ name: "Authorization", value }]);
});

test("what is not a server takes no values", () => {
  const skill = catalogEntry({
    id: "s",
    name: "s",
    spec: { kind: "skill", content: "Always…", applies: "always", files: [] },
  });

  expect(fromCatalog(skill, { KEY: "k" })).toEqual({ spec: skill.spec, secrets: [] });
});
