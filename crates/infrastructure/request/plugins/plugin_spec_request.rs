use crate::request::{HookEventRequest, McpTransportRequest, SkillUseRequest};
use cyrano_domain::value_objects::{McpTransport, PluginSpec};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PluginSpecRequest {
    Mcp {
        transport: McpTransportRequest,
    },
    /// One written by the user, without files.
    Skill {
        content: String,
        applies: SkillUseRequest,
    },
    Hook {
        event: HookEventRequest,
        tools: Vec<String>,
        pattern: Option<String>,
        command: String,
    },
}

impl From<PluginSpecRequest> for PluginSpec {
    fn from(spec: PluginSpecRequest) -> Self {
        match spec {
            PluginSpecRequest::Mcp { transport } => Self::Mcp {
                transport: match transport {
                    McpTransportRequest::Stdio {
                        command,
                        args,
                        env,
                        secrets,
                    } => McpTransport::Stdio {
                        command,
                        args,
                        env,
                        secrets,
                    },
                    McpTransportRequest::Http {
                        url,
                        headers,
                        secrets,
                    } => McpTransport::Http {
                        url,
                        headers,
                        secrets,
                    },
                },
            },
            PluginSpecRequest::Skill { content, applies } => Self::Skill {
                content,
                applies: applies.into(),
                files: vec![],
            },
            PluginSpecRequest::Hook {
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
