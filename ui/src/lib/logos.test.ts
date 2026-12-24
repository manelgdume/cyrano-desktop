import { hasLogo } from "@/components/brand-logo";
import { modelLogo, pluginLogo, providerLogo } from "./logos";

const logoOf = (provider: string, modelId: string) => modelLogo({ provider, modelId });

test.each([
  ["anthropic", "claude-opus-5-5", "claude"],
  ["openai", "gpt-5.5", "openai"],
  ["openai", "o4-mini", "openai"],
  ["google", "gemini-3-pro", "gemini"],
  ["xai", "grok-5", "grok"],
  ["ollama", "gemma4:e4b", "gemma"],
  ["ollama", "gpt-oss:20b", "openai"],
  ["ollama", "llama3.3", "meta"],
  ["lmstudio", "deepseek-r1-distill-llama-8b", "deepseek"],
  ["openrouter", "qwen/qwen3-coder", "qwen"],
  ["openrouter", "mistralai/devstral-2", "mistral"],
  ["openrouter", "mistralai/Mixtral-8x22B", "mistral"],
  ["openrouter", "z-ai/glm-5", "zai"],
  ["openrouter", "moonshotai/kimi-k3", "kimi"],
  ["openrouter", "nvidia/llama-nemotron", "nvidia"],
])("a model of %s called %s has the logo of its family", (provider, modelId, logo) => {
  expect(logoOf(provider, modelId)).toBe(logo);
  expect(hasLogo(logo)).toBe(true);
});

test("a model of no known family has the logo of its provider, if it has one", () => {
  expect(logoOf("ollama", "starcoder2")).toBe("ollama");
  expect(logoOf("custom-1", "starcoder2")).toBeNull();
});

test.each(["anthropic", "openai", "google", "xai", "deepseek", "openrouter", "ollama", "lmstudio"])(
  "the logo of %s comes with the app",
  (provider) => {
    expect(hasLogo(providerLogo(provider)!)).toBe(true);
  },
);

test("only what the app knows has the logo of a company", () => {
  expect(pluginLogo("io.github.github/github-mcp-server")).toBe("github");
  expect(pluginLogo("https://github.com/anthropics/skills#skills/frontend-design")).toBe("claude");
  expect(pluginLogo("io.github.somebody/github")).toBeNull();
  expect(pluginLogo("https://github.com/anthropics-fake/skills#x")).toBeNull();
  expect(pluginLogo(null)).toBeNull();
});
