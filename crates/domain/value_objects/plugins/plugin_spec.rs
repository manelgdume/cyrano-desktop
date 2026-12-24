use crate::exceptions::PluginError;
use crate::value_objects::{HookEvent, McpTransport, PluginKind, SkillUse};
use serde::{Deserialize, Serialize};

/// What a plugin is made of, by kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PluginSpec {
    Mcp {
        transport: McpTransport,
    },
    Skill {
        content: String,
        #[serde(default)]
        applies: SkillUse,
        /// Paths of the files that come with it, from its folder.
        #[serde(default)]
        files: Vec<String>,
    },
    Hook {
        event: HookEvent,
        /// Names of the tools it is for, where `*` is any text; none for all of them.
        #[serde(default)]
        tools: Vec<String>,
        /// What the command or the path must have, or all of it when it has a `*` (any text).
        #[serde(default)]
        pattern: Option<String>,
        command: String,
    },
}

impl PluginSpec {
    /// Instructions that go in every prompt, with nothing else.
    pub fn always_skill(content: &str) -> Self {
        Self::Skill {
            content: content.into(),
            applies: SkillUse::Always,
            files: vec![],
        }
    }

    pub fn kind(&self) -> PluginKind {
        match self {
            Self::Mcp { .. } => PluginKind::Mcp,
            Self::Skill { .. } => PluginKind::Skill,
            Self::Hook { .. } => PluginKind::Hook,
        }
    }

    pub fn validate(&self) -> Result<(), PluginError> {
        let bad = |field: &'static str, reason: &str| {
            Err(PluginError::InvalidValue {
                field,
                reason: reason.into(),
            })
        };
        match self {
            Self::Mcp {
                transport: McpTransport::Stdio { command, .. },
            } if command.trim().is_empty() => bad("plugin.command", "must not be empty"),
            Self::Mcp {
                transport: McpTransport::Http { url, .. },
            } if !(url.starts_with("http://") || url.starts_with("https://")) => {
                bad("plugin.url", "must start with http:// or https://")
            }
            Self::Skill { content, .. } if content.trim().is_empty() => {
                bad("plugin.content", "must not be empty")
            }
            Self::Skill { content, .. } if content.len() > 100_000 => {
                bad("plugin.content", "is longer than 100 000 characters")
            }
            Self::Hook { command, .. } if command.trim().is_empty() => {
                bad("plugin.command", "must not be empty")
            }
            Self::Hook {
                event,
                tools,
                pattern,
                ..
            } if !event.is_about_a_tool() && !(tools.is_empty() && pattern.is_none()) => {
                bad("plugin.tools", "only a hook about a tool can be for some tools")
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_address_must_be_http() {
        let spec = PluginSpec::Mcp {
            transport: McpTransport::Http {
                url: "ftp://x".into(),
                headers: vec![],
                secrets: vec![],
            },
        };

        assert!(matches!(
            spec.validate(),
            Err(PluginError::InvalidValue {
                field: "plugin.url",
                ..
            })
        ));
    }

    #[test]
    fn reads_stored_hook_specs() {
        let spec: PluginSpec =
            serde_json::from_str(r#"{"kind":"hook","event":"pre_tool_use","command":"x"}"#).unwrap();
        assert_eq!(spec.kind(), PluginKind::Hook);
    }

    #[test]
    fn only_a_hook_about_a_tool_can_be_for_some() {
        for event in HookEvent::ALL {
            for (tools, pattern) in [
                (vec!["bash".to_string()], None),
                (vec![], Some("*.rs".to_string())),
            ] {
                let spec = PluginSpec::Hook {
                    event,
                    tools,
                    pattern,
                    command: "x".into(),
                };

                assert_eq!(spec.validate().is_ok(), event.is_about_a_tool(), "{spec:?}");
            }
        }
    }
}
