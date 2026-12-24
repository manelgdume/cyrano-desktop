//! MCP servers many people use, from the companies behind them where they have one. Those that
//! only take a sign-in in the browser (OAuth) are left out, since the app has none.

use cyrano_domain::entities::{CatalogEntry, CatalogInput};
use cyrano_domain::value_objects::{McpTransport, PluginCategory, PluginSpec};

/// How a well-known server is offered.
struct Server {
    /// Its name in the official registry, when it is there.
    id: &'static str,
    name: &'static str,
    description: &'static str,
    homepage: &'static str,
}

pub(super) struct PopularServers;

impl PopularServers {
    /// By category, and in each the ones useful to more people first.
    pub(super) fn entries() -> Vec<CatalogEntry> {
        [
            (PluginCategory::Code, Self::for_code()),
            (PluginCategory::Planning, Self::for_teams()),
            (PluginCategory::Services, Self::for_services()),
            (PluginCategory::Databases, Self::for_data()),
            (PluginCategory::WebSearch, Self::for_searching()),
            (PluginCategory::Documentation, Self::for_docs()),
        ]
        .into_iter()
        .flat_map(|(category, entries)| {
            entries.into_iter().map(move |entry| CatalogEntry {
                category: Some(category),
                ..entry
            })
        })
        .collect()
    }

    fn for_code() -> Vec<CatalogEntry> {
        vec![
            Server {
                id: "io.github.github/github-mcp-server",
                name: "GitHub",
                description: "Repositories, issues, pull requests and Actions.",
                homepage: "https://github.com/github/github-mcp-server",
            }
            .remote(
                "https://api.githubcopilot.com/mcp/",
                vec![Self::bearer("A personal access token of GitHub")],
            ),
            Server {
                id: "io.github.microsoft/playwright-mcp",
                name: "Playwright",
                description: "Drives a browser: opens pages, clicks, types and takes screenshots.",
                homepage: "https://github.com/microsoft/playwright-mcp",
            }
            .npm(&["@playwright/mcp"], vec![]),
            Server {
                id: "io.github.ChromeDevTools/chrome-devtools-mcp",
                name: "Chrome DevTools",
                description: "Looks into a page in Chrome: console, network, performance and styles.",
                homepage: "https://github.com/ChromeDevTools/chrome-devtools-mcp",
            }
            .npm(&["chrome-devtools-mcp"], vec![]),
        ]
    }

    fn for_teams() -> Vec<CatalogEntry> {
        vec![
            Server {
                id: "app.linear/linear",
                name: "Linear",
                description: "Issues, projects and comments.",
                homepage: "https://linear.app/docs/mcp",
            }
            .remote(
                "https://mcp.linear.app/mcp",
                vec![Self::bearer("A personal API key of Linear")],
            ),
            Server {
                id: "com.notion/mcp",
                name: "Notion",
                description: "Searches, reads and writes the pages you share with your integration.",
                homepage: "https://github.com/makenotion/notion-mcp-server",
            }
            .npm(
                &["@notionhq/notion-mcp-server"],
                vec![Self::key("NOTION_TOKEN", "The secret of your Notion integration")],
            ),
            Server {
                id: "io.github.GLips/Figma-Context-MCP",
                name: "Figma",
                description:
                    "Layouts and styles of your Figma files, to turn them into code. Made by Framelink.",
                homepage: "https://github.com/GLips/Figma-Context-MCP",
            }
            .npm(
                &["figma-developer-mcp", "--stdio"],
                vec![Self::key("FIGMA_API_KEY", "A personal access token of Figma")],
            ),
        ]
    }

    fn for_services() -> Vec<CatalogEntry> {
        vec![
            Server {
                id: "io.github.getsentry/sentry-mcp",
                name: "Sentry",
                description: "Errors and performance issues of your apps, with what caused them.",
                homepage: "https://github.com/getsentry/sentry-mcp",
            }
            .npm(
                &["@sentry/mcp-server"],
                vec![Self::key("SENTRY_AUTH_TOKEN", "A user auth token of Sentry")],
            ),
            Server {
                id: "com.stripe/mcp",
                name: "Stripe",
                description: "Customers, payments, subscriptions and the documentation of Stripe.",
                homepage: "https://docs.stripe.com/mcp",
            }
            .remote(
                "https://mcp.stripe.com",
                vec![Self::bearer("An agent API key of Stripe")],
            ),
            Server {
                id: "com.postman/postman-mcp-server",
                name: "Postman",
                description: "Collections, environments and APIs of your workspaces.",
                homepage: "https://github.com/postmanlabs/postman-mcp-server",
            }
            .npm(
                &["@postman/postman-mcp-server"],
                vec![Self::key("POSTMAN_API_KEY", "An API key of Postman")],
            ),
        ]
    }

    fn for_data() -> Vec<CatalogEntry> {
        vec![
            Server {
                id: "com.supabase/mcp",
                name: "Supabase",
                description: "Tables, queries, migrations and logs of your projects.",
                homepage: "https://supabase.com/docs/guides/getting-started/mcp",
            }
            .npm(
                &["@supabase/mcp-server-supabase"],
                vec![Self::key(
                    "SUPABASE_ACCESS_TOKEN",
                    "A personal access token of Supabase",
                )],
            ),
            Server {
                id: "com.neon/mcp",
                name: "Neon",
                description: "Postgres databases, branches and queries.",
                homepage: "https://neon.com/docs/ai/neon-mcp-server",
            }
            .remote(
                "https://mcp.neon.tech/mcp",
                vec![Self::bearer("An API key of Neon")],
            ),
            Server {
                id: "io.github.mongodb-js/mongodb-mcp-server",
                name: "MongoDB",
                description: "Reads the collections, schemas and indexes of a database.",
                homepage: "https://github.com/mongodb-js/mongodb-mcp-server",
            }
            .npm(
                &["mongodb-mcp-server", "--readOnly"],
                vec![Self::key(
                    "MDB_MCP_CONNECTION_STRING",
                    "The connection string of the database",
                )],
            ),
        ]
    }

    fn for_searching() -> Vec<CatalogEntry> {
        vec![
            Server {
                id: "ai.exa/exa",
                name: "Exa",
                description: "Searches the web and code, and reads pages.",
                homepage: "https://docs.exa.ai/reference/exa-mcp",
            }
            .remote("https://mcp.exa.ai/mcp", vec![]),
            Server {
                id: "io.github.brave/brave-search-mcp-server",
                name: "Brave Search",
                description: "Searches the web, news, images and places.",
                homepage: "https://github.com/brave/brave-search-mcp-server",
            }
            .npm(
                &["@brave/brave-search-mcp-server"],
                vec![Self::key("BRAVE_API_KEY", "An API key of Brave Search")],
            ),
            Server {
                id: "io.github.tavily-ai/tavily-mcp",
                name: "Tavily",
                description: "Searches the web and gets the content of pages.",
                homepage: "https://github.com/tavily-ai/tavily-mcp",
            }
            .npm(
                &["tavily-mcp"],
                vec![Self::key("TAVILY_API_KEY", "An API key of Tavily")],
            ),
            Server {
                id: "ai.perplexity/mcp-server",
                name: "Perplexity",
                description: "Answers and research from the web, with their sources.",
                homepage: "https://github.com/perplexityai/modelcontextprotocol",
            }
            .npm(
                &["@perplexity-ai/mcp-server"],
                vec![Self::key("PERPLEXITY_API_KEY", "An API key of Perplexity")],
            ),
            Server {
                id: "io.github.firecrawl/firecrawl-mcp-server",
                name: "Firecrawl",
                description: "Turns pages and whole sites into text the agent can read.",
                homepage: "https://github.com/firecrawl/firecrawl-mcp-server",
            }
            .npm(
                &["firecrawl-mcp"],
                vec![Self::key("FIRECRAWL_API_KEY", "An API key of Firecrawl")],
            ),
        ]
    }

    fn for_docs() -> Vec<CatalogEntry> {
        vec![
            Server {
                id: "io.github.upstash/context7",
                name: "Context7",
                description: "Up-to-date documentation and examples of thousands of libraries.",
                homepage: "https://context7.com",
            }
            .npm(
                &["@upstash/context7-mcp"],
                vec![CatalogInput {
                    required: false,
                    ..Self::key("CONTEXT7_API_KEY", "Only for higher limits")
                }],
            ),
            Server {
                id: "deepwiki",
                name: "DeepWiki",
                description: "Answers questions about any public GitHub repository.",
                homepage: "https://docs.devin.ai/work-with-devin/deepwiki-mcp",
            }
            .remote("https://mcp.deepwiki.com/mcp", vec![]),
            Server {
                id: "com.microsoft/microsoft-learn-mcp",
                name: "Microsoft Learn",
                description: "The documentation of Azure, .NET and everything else of Microsoft.",
                homepage: "https://learn.microsoft.com/training/support/mcp",
            }
            .remote("https://learn.microsoft.com/api/mcp", vec![]),
            Server {
                id: "cloudflare-docs",
                name: "Cloudflare Docs",
                description: "The documentation of Workers, R2, D1 and the rest of Cloudflare.",
                homepage: "https://developers.cloudflare.com/agents/model-context-protocol/",
            }
            .remote("https://docs.mcp.cloudflare.com/mcp", vec![]),
            Server {
                id: "co.huggingface/hf-mcp-server",
                name: "Hugging Face",
                description: "Finds models, datasets, papers and Spaces.",
                homepage: "https://huggingface.co/settings/mcp",
            }
            .remote("https://huggingface.co/mcp", vec![]),
        ]
    }

    /// A key the server can't do without.
    fn key(name: &str, description: &str) -> CatalogInput {
        CatalogInput {
            name: name.into(),
            description: description.into(),
            required: true,
            secret: true,
            default: None,
            prefix: None,
        }
    }

    /// The same, for a server on the web.
    fn bearer(description: &str) -> CatalogInput {
        CatalogInput {
            prefix: Some("Bearer ".into()),
            ..Self::key("Authorization", description)
        }
    }
}

impl Server {
    /// Run with `npx`: its package and arguments.
    fn npm(self, package: &[&str], inputs: Vec<CatalogInput>) -> CatalogEntry {
        let args = ["-y"].iter().chain(package).map(|arg| arg.to_string()).collect();
        let transport = McpTransport::Stdio {
            command: "npx".into(),
            args,
            env: vec![],
            secrets: Self::names(&inputs),
        };
        self.entry(transport, inputs)
    }

    /// On the web.
    fn remote(self, url: &str, inputs: Vec<CatalogInput>) -> CatalogEntry {
        let transport = McpTransport::Http {
            url: url.into(),
            headers: vec![],
            secrets: Self::names(&inputs),
        };
        self.entry(transport, inputs)
    }

    fn names(inputs: &[CatalogInput]) -> Vec<String> {
        inputs.iter().map(|input| input.name.clone()).collect()
    }

    fn entry(self, transport: McpTransport, inputs: Vec<CatalogInput>) -> CatalogEntry {
        CatalogEntry {
            id: self.id.into(),
            name: self.name.into(),
            description: self.description.into(),
            spec: PluginSpec::Mcp { transport },
            category: None,
            homepage: Some(self.homepage.into()),
            inputs,
        }
    }
}
