//! Plugins: MCP servers (extra tools), skills (extra instructions) and hooks (commands
//! run at some moments of an agent's work).

use crate::entities::PluginId;
use crate::exceptions::PluginError;
use crate::value_objects::{PluginKind, PluginSpec, SkillUse};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plugin {
    pub id: PluginId,
    pub name: String,
    pub description: String,
    pub spec: PluginSpec,
    /// Whether the agents use it, in every session.
    pub enabled: bool,
    /// Catalog entry it was installed from.
    pub source: Option<String>,
    pub created_at: OffsetDateTime,
}

impl Plugin {
    pub fn new(
        id: PluginId,
        name: &str,
        description: &str,
        spec: PluginSpec,
        source: Option<String>,
        now: OffsetDateTime,
    ) -> Result<Self, PluginError> {
        let plugin = Self {
            id,
            name: name.trim().into(),
            description: description.trim().into(),
            spec,
            enabled: true,
            source,
            created_at: now,
        };
        plugin.validate()?;
        Ok(plugin)
    }

    /// The same skill with other words; its files stay. For any other plugin it is an error.
    pub fn rewritten_skill(
        &self,
        name: &str,
        description: &str,
        new_content: String,
        new_use: SkillUse,
    ) -> Result<Self, PluginError> {
        let mut plugin = self.clone();
        let PluginSpec::Skill { content, applies, .. } = &mut plugin.spec else {
            return Err(PluginError::InvalidValue {
                field: "plugin",
                reason: "is not a skill".into(),
            });
        };
        *content = new_content;
        *applies = new_use;
        plugin.name = name.trim().into();
        plugin.description = description.trim().into();
        plugin.validate()?;
        Ok(plugin)
    }

    fn validate(&self) -> Result<(), PluginError> {
        let bad = |field: &'static str, reason: &str| {
            Err(PluginError::InvalidValue {
                field,
                reason: reason.into(),
            })
        };
        if self.name.is_empty() || self.name.chars().count() > 60 {
            return bad("plugin.name", "must be 1 to 60 characters");
        }
        let when_relevant = matches!(
            self.spec,
            PluginSpec::Skill {
                applies: SkillUse::WhenRelevant,
                ..
            }
        );
        // The agent has nothing else to know when to read it.
        if when_relevant && self.description.is_empty() {
            return bad("plugin.description", "must say when to use the skill");
        }
        self.spec.validate()
    }

    pub fn kind(&self) -> PluginKind {
        self.spec.kind()
    }

    /// Names of the MCP server's values kept in the keychain (tokens, API keys).
    pub fn secret_names(&self) -> &[String] {
        match &self.spec {
            PluginSpec::Mcp { transport } => transport.secret_names(),
            _ => &[],
        }
    }

    /// Keychain key of one of those values.
    pub fn secret_key(&self, name: &str) -> String {
        format!("plugin:{}:{name}", self.id)
    }

    /// What the names of its tools are like, for a hook about all of them.
    pub fn tool_pattern(&self) -> Option<String> {
        (self.kind() == PluginKind::Mcp).then(|| format!("mcp__{}__*", self.slug()))
    }

    /// Short identifier used in tool names: `mcp__<slug>__<tool>`.
    pub fn slug(&self) -> String {
        let mut slug: String = self
            .name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        slug = slug
            .split('_')
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        slug.truncate(20);
        if slug.is_empty() {
            slug = "plugin".into();
        }
        format!("{slug}{}", &self.id.to_string().replace('-', "")[28..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn slug_is_tool_name_safe_and_unique() {
        let plugin = Plugin::new(
            PluginId(Uuid::from_u128(0xabcd)),
            "GitHub (official)",
            "",
            PluginSpec::always_skill("x"),
            None,
            OffsetDateTime::UNIX_EPOCH,
        )
        .unwrap();

        assert_eq!(plugin.slug(), "github_officialabcd");
    }

    fn written_skill(description: &str, applies: SkillUse) -> Result<Plugin, PluginError> {
        let spec = PluginSpec::Skill {
            content: "Be brief.".into(),
            applies,
            files: vec!["notes.md".into()],
        };
        let id = PluginId(Uuid::nil());
        Plugin::new(id, "Brief", description, spec, None, OffsetDateTime::UNIX_EPOCH)
    }

    #[test]
    fn a_skill_read_when_relevant_must_say_when() {
        for (description, applies, is_valid) in [
            ("When you write", SkillUse::WhenRelevant, true),
            (" ", SkillUse::WhenRelevant, false),
            ("", SkillUse::Always, true),
        ] {
            let skill = written_skill(description, applies);

            assert_eq!(skill.is_ok(), is_valid, "{description:?} {applies:?}");
        }
    }

    #[test]
    fn a_skill_keeps_its_files_when_it_is_rewritten() {
        let skill = written_skill("When you write", SkillUse::WhenRelevant).unwrap();

        let rewritten = skill.rewritten_skill(" Short ", "", "Be short.".into(), SkillUse::Always);

        let expected = Plugin {
            name: "Short".into(),
            description: String::new(),
            spec: PluginSpec::Skill {
                content: "Be short.".into(),
                applies: SkillUse::Always,
                files: vec!["notes.md".into()],
            },
            ..skill
        };
        assert_eq!(rewritten, Ok(expected));
    }
}
