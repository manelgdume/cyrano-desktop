/** The name of a file of `assets/logos`. */
export type LogoName = string;

/** The logos of the well-known servers and hooks, by their id in the catalog. */
const PLUGIN_LOGOS: Record<string, LogoName> = {
  "io.github.github/github-mcp-server": "github",
  "io.github.ChromeDevTools/chrome-devtools-mcp": "googlechrome",
  "app.linear/linear": "linear",
  "com.notion/mcp": "notion",
  "io.github.GLips/Figma-Context-MCP": "figma",
  "io.github.getsentry/sentry-mcp": "sentry",
  "com.stripe/mcp": "stripe",
  "com.postman/postman-mcp-server": "postman",
  "com.supabase/mcp": "supabase",
  "com.neon/mcp": "neon",
  "io.github.mongodb-js/mongodb-mcp-server": "mongodb",
  "ai.exa/exa": "exa",
  "io.github.brave/brave-search-mcp-server": "brave",
  "io.github.tavily-ai/tavily-mcp": "tavily",
  "ai.perplexity/mcp-server": "perplexity",
  "io.github.firecrawl/firecrawl-mcp-server": "firecrawl",
  // Context7 is from Upstash, and DeepWiki from Devin.
  "io.github.upstash/context7": "upstash",
  deepwiki: "devin",
  "com.microsoft/microsoft-learn-mcp": "microsoft",
  "cloudflare-docs": "cloudflare",
  "co.huggingface/hf-mcp-server": "huggingface",
  "hook-prettier": "prettier",
};

/** Those of the skills of a repository, by who has it. */
const SKILL_LOGOS: Record<string, LogoName> = {
  "https://github.com/anthropics/": "claude",
  "https://github.com/vercel-labs/": "vercel",
};

const PROVIDER_LOGOS: Record<string, LogoName> = {
  anthropic: "claude",
  openai: "openai",
  google: "gemini",
  xai: "grok",
  deepseek: "deepseek",
  openrouter: "openrouter",
  ollama: "ollama",
  lmstudio: "lmstudio",
};

/** The families of models, by what their ids have. The first one that is there counts: a
 *  `deepseek-r1-distill-llama` is from DeepSeek. */
const FAMILIES: [RegExp, LogoName][] = [
  [/claude|anthropic/, "claude"],
  [/gemma/, "gemma"],
  [/gemini/, "gemini"],
  [/grok|x-ai/, "grok"],
  [/deepseek/, "deepseek"],
  [/nemotron|nvidia/, "nvidia"],
  [/qwen|qwq/, "qwen"],
  [/(mi|mini|magi|code|dev|pix)s?x?tral/, "mistral"],
  [/llama/, "meta"],
  [/kimi|moonshot/, "kimi"],
  [/minimax/, "minimax"],
  [/glm|z-ai/, "zai"],
  [/command-|cohere|\baya\b/, "cohere"],
  [/\bphi-?\d|microsoft/, "microsoft"],
  [/sonar|perplexity/, "perplexity"],
  [/gpt|openai|\bo\d/, "openai"],
];

/** The logo of a plugin by where it came from. One the app does not know has none: anybody can
 *  give theirs the name of a company. */
export function pluginLogo(source: string | null): LogoName | null {
  if (!source) return null;
  const owner = Object.keys(SKILL_LOGOS).find((address) => source.startsWith(address));
  return PLUGIN_LOGOS[source] ?? (owner ? SKILL_LOGOS[owner]! : null);
}

export const providerLogo = (id: string): LogoName | null => PROVIDER_LOGOS[id] ?? null;

/** The logo of the family of a model, or else that of its provider. */
export function modelLogo({ provider, modelId }: { provider: string; modelId: string }): LogoName | null {
  const id = modelId.toLowerCase();
  return FAMILIES.find(([family]) => family.test(id))?.[1] ?? providerLogo(provider);
}

/** Whether a provider has models of others, as OpenRouter or Ollama. */
export const hasManyFamilies = (provider: string) =>
  !["anthropic", "openai", "google", "xai", "deepseek"].includes(provider);
