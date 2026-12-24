use crate::response::{HookEventResponse, McpTransportResponse, SkillUseResponse};
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PluginSpecResponse {
    Mcp {
        transport: McpTransportResponse,
    },
    Skill {
        content: String,
        applies: SkillUseResponse,
        /// The files that came with it, by their path in its folder.
        files: Vec<String>,
    },
    Hook {
        event: HookEventResponse,
        tools: Vec<String>,
        pattern: Option<String>,
        command: String,
    },
}

impl From<PluginSpec> for PluginSpecResponse {
    fn from(spec: PluginSpec) -> Self {
        match spec {
            PluginSpec::Mcp { transport } => Self::Mcp {
                transport: match transport {
                    McpTransport::Stdio {
                        command,
                        args,
                        env,
                        secrets,
                    } => McpTransportResponse::Stdio {
                        command,
                        args,
                        env,
                        secrets,
                    },
                    McpTransport::Http {
                        url,
                        headers,
                        secrets,
                    } => McpTransportResponse::Http {
                        url,
                        headers,
                        secrets,
                    },
                },
            },
            PluginSpec::Skill {
                content,
                applies,
                files,
            } => Self::Skill {
                content,
                applies: applies.into(),
                files,
            },
            PluginSpec::Hook {
                event,
                tools,
                pattern,
                command,
            } => Self::Hook {
                event: event.into(),
                tools,
                pattern,
                command,
            },
        }
    }
}
